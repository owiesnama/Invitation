use std::fs;
use std::sync::LazyLock;
use std::time::{Duration, SystemTime};

use laravel::storage;
use laravel::stream::TryStreamExt;
use minijinja::{Environment, Value, context};
use resvg::{tiny_skia, usvg};
use sha2::{Digest, Sha256};

use crate::models::Invitation;
use crate::support::themes::{self, DEFAULT_THEME, Look};
use crate::support::wedding::{self, Wedding};

/// The picture messaging apps show beside the invitation's link. Each theme draws its own in `og.svg`, a template
/// filled with the couple's details and drawn here, because crawlers never run the invitation's JavaScript.
pub const WIDTH: u32 = 1200;
pub const HEIGHT: u32 = 630;

const FONTS: &str = "resources/fonts";
const FOLDER: &str = "share-cards";
const JPEG_QUALITY: u8 = 86;

static FONT_LIBRARY: LazyLock<usvg::FontdbResolver> = LazyLock::new(|| {
    usvg::FontdbResolver::new(|| {
        let mut fonts = usvg::fontdb::Database::new();
        for file in fs::read_dir(FONTS).into_iter().flatten().flatten() {
            let path = file.path();
            if path.extension().is_none_or(|extension| extension != "ttf") {
                continue;
            }
            if let Ok(data) = fs::read(path) {
                fonts.load_font_data(data);
            }
        }
        fonts
    })
});

/// How large a card is drawn: in full for link previews, or at half its size for the gallery's pictures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Full,
    Half,
}

impl Size {
    fn scale(self) -> u32 {
        match self {
            Self::Full => 1,
            Self::Half => 2,
        }
    }
}

/// A card for one invitation's theme and details, or for a theme's demo. Its version changes whenever either does,
/// so messaging apps that cache a link's picture fetch the new one.
pub struct ShareCard {
    /// Where its files are kept: one folder per invitation, and one per theme's demo.
    folder: String,
    theme: String,
    template: String,
    look: Look,
    pub version: String,
}

impl ShareCard {
    pub fn of(invitation_id: u64, theme: &str, wedding: &Wedding, look: &Look) -> laravel::Result<Self> {
        let theme = if themes::exists(theme) { theme } else { DEFAULT_THEME };
        let template =
            fs::read_to_string(template_path(theme)).or_else(|_| fs::read_to_string(template_path(DEFAULT_THEME)))?;

        let mut fingerprint = Sha256::new();
        fingerprint.update(theme);
        fingerprint.update(&template);
        fingerprint.update(serde_json::to_vec(wedding)?);
        fingerprint.update(serde_json::to_vec(&look.tokens)?);
        let version = hex::encode(&fingerprint.finalize()[..8]);

        Ok(Self {
            folder: folder(invitation_id),
            theme: theme.to_string(),
            template,
            look: look.clone(),
            version,
        })
    }

    /// The card the invitation's links show now: its active theme with its applied details.
    pub async fn current(invitation: &Invitation) -> laravel::Result<Self> {
        let theme = invitation.active_theme();

        Self::of(
            invitation.id,
            &theme,
            &invitation.wedding(),
            &invitation.look(&theme, &invitation.allowance().await?),
        )
    }

    /// The card a theme's demo shows: the theme's default look with the sample details, which only the theme's card
    /// itself can change. `None` for a theme the library doesn't have.
    pub fn demo(theme: &str) -> laravel::Result<Option<Self>> {
        let Some(found) = themes::find(theme) else {
            return Ok(None);
        };
        let card = Self::of(0, theme, &wedding::sample(), &found.look(None))?;

        Ok(Some(Self {
            folder: format!("{FOLDER}/demos/{theme}"),
            ..card
        }))
    }

    pub fn path(&self) -> String {
        self.path_at(Size::Full)
    }

    pub fn path_at(&self, size: Size) -> String {
        let suffix = match size {
            Size::Full => "",
            Size::Half => "-half",
        };

        format!("{}/{}-{}{suffix}.jpg", self.folder, self.theme, self.version)
    }

    /// Draws the card unless it is already stored, and returns where it is.
    pub async fn store(&self, wedding: &Wedding) -> laravel::Result<String> {
        let path = self.path();

        if storage::missing(&path).await? {
            storage::put(&path, self.draw(wedding)?).await?;
        }

        Ok(path)
    }

    /// Draws the demo's card at this size unless it is already stored, clearing away the cards of the theme's
    /// earlier versions, and returns where it is.
    pub async fn store_demo(&self, size: Size) -> laravel::Result<String> {
        let path = self.path_at(size);
        if !storage::missing(&path).await? {
            return Ok(path);
        }

        storage::put(&path, self.draw_at(&wedding::sample(), size)?).await?;
        let kept = [self.path_at(Size::Full), self.path_at(Size::Half)];
        let stored: Vec<String> = storage::files(&self.folder)?.try_collect().await?;
        for card in stored.iter().filter(|card| !kept.contains(card)) {
            // During a release the previous one may still serve, and draw, the version it knows: a card drawn in the
            // last few minutes is left for the next redraw, so neither deletes what the other is serving.
            if is_recent(storage::last_modified(card).await?) {
                continue;
            }
            storage::delete(card).await?;
        }

        Ok(path)
    }

    /// Draws the card as a JPEG.
    pub fn draw(&self, wedding: &Wedding) -> laravel::Result<Vec<u8>> {
        self.draw_at(wedding, Size::Full)
    }

    pub fn draw_at(&self, wedding: &Wedding, size: Size) -> laravel::Result<Vec<u8>> {
        draw_svg(&fill(&self.template, wedding, &self.look)?, size)
    }
}

/// Draws a picture from an SVG at the card's size, with the fonts in `resources/fonts/`, as a JPEG: a card, or the
/// site's own link preview picture.
pub fn draw_svg(svg: &str, size: Size) -> laravel::Result<Vec<u8>> {
    let tree = parse(svg)?;
    let (width, height) = (WIDTH / size.scale(), HEIGHT / size.scale());
    let shrink = 1.0 / size.scale() as f32;

    let mut pixels = tiny_skia::Pixmap::new(width, height).ok_or_else(|| laravel::Error::msg("no room to draw"))?;
    pixels.fill(tiny_skia::Color::WHITE);
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(shrink, shrink),
        &mut pixels.as_mut(),
    );

    let rgb: Vec<u8> = pixels
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let colour = pixel.demultiply();
            [colour.red(), colour.green(), colour.blue()]
        })
        .collect();
    let mut jpeg = Vec::new();
    jpeg_encoder::Encoder::new(&mut jpeg, JPEG_QUALITY).encode(
        &rgb,
        width as u16,
        height as u16,
        jpeg_encoder::ColorType::Rgb,
    )?;

    Ok(jpeg)
}

/// Draws the card an invitation's links will show and clears away the cards it replaces. The change that called for it
/// is already saved, so a failure, such as the bucket being out of reach, is only logged: the card is drawn when it
/// is next asked for.
pub async fn refresh(invitation: &Invitation) {
    if let Err(error) = redraw(invitation).await {
        tracing::warn!(
            "The share card of invitation {} could not be redrawn ({error}).",
            invitation.id
        );
    }
}

async fn redraw(invitation: &Invitation) -> laravel::Result<()> {
    let kept = ShareCard::current(invitation)
        .await?
        .store(&invitation.wedding())
        .await?;

    let stored: Vec<String> = storage::files(&folder(invitation.id))?.try_collect().await?;
    for card in stored.iter().filter(|card| **card != kept) {
        storage::delete(card).await?;
    }

    Ok(())
}

/// How long a demo card another version drew is kept before a redraw may delete it.
const DEMO_CARD_GRACE: Duration = Duration::from_secs(15 * 60);

/// Whether a file changed within the grace period; a time that can't be read counts as recent, so it is kept.
fn is_recent(modified: Option<SystemTime>) -> bool {
    modified
        .and_then(|modified| SystemTime::now().duration_since(modified).ok())
        .is_none_or(|age| age < DEMO_CARD_GRACE)
}

fn folder(invitation_id: u64) -> String {
    format!("{FOLDER}/{invitation_id}")
}

fn template_path(theme: &str) -> String {
    format!("{}/{theme}/og.svg", themes::LIBRARY)
}

fn fill(template: &str, wedding: &Wedding, look: &Look) -> laravel::Result<String> {
    let mut templates = Environment::new();
    templates.set_auto_escape_callback(|_| minijinja::AutoEscape::Html);
    // A blank piece of wording is `none`, which should print as nothing rather than the word "none"...
    templates.set_formatter(|out, state, value| {
        if value.is_none() || value.is_undefined() {
            return Ok(());
        }
        minijinja::escape_formatter(out, state, value)
    });
    templates.add_function("fit", fit);
    templates
        .add_template("og.svg", template)
        .map_err(laravel::Error::from)?;

    templates
        .get_template("og.svg")
        .and_then(|card| {
            card.render(context! {
                wedding => Value::from_serialize(wedding),
                names => Value::from_serialize(wedding.names()),
                settings => Value::from_serialize(look),
                date => context! {
                    ar => Value::from_serialize(wedding.date_in_arabic()),
                    en => Value::from_serialize(wedding.date_in_english()),
                },
                venue => Value::from_serialize(wedding.agenda.iter().find(|item| item.place.ar.is_some() || item.place.en.is_some()).map(|item| &item.place)),
                address => Value::from_serialize(wedding.agenda.iter().find(|item| item.address.ar.is_some() || item.address.en.is_some()).map(|item| &item.address)),
            })
        })
        .map_err(laravel::Error::from)
}

/// The largest font size, up to `size`, at which `text` set in `family` fits in `width`. Measured with the same
/// fonts the card is drawn with, so long names shrink instead of running off the card.
fn fit(text: Option<String>, family: String, size: f32, width: f32, weight: Option<u16>) -> f32 {
    let Some(text) = text.filter(|text| !text.is_empty()) else {
        return size;
    };
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="20000" height="2000"><text x="10" y="1000" font-family="{}" font-weight="{}" font-size="{size}">{}</text></svg>"#,
        escape(&family),
        weight.unwrap_or(400),
        escape(&text),
    );
    let measured = parse(&svg)
        .ok()
        .and_then(|tree| tree.root().abs_bounding_box().map(|bounds| bounds.width()));

    match measured {
        Some(measured) if measured > width => (size * width / measured).floor(),
        _ => size,
    }
}

fn parse(svg: &str) -> laravel::Result<usvg::Tree> {
    let resolvers = usvg::Resolvers {
        image_href: Default::default(),
        font: &*FONT_LIBRARY,
    };

    usvg::Tree::from_str(svg, &usvg::Options::default(), &resolvers).map_err(laravel::Error::from)
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
