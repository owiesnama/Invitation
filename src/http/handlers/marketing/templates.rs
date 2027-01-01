use laravel::auth::Auth;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::http::Lang;
use crate::http::handlers::marketing::{self, About, Picture, starts};
use crate::models::{MediaKind, Package, Snapshot, User};
use crate::support::share_card::ShareCard;
use crate::support::themes::{self, Bilingual, Look, Theme};
use crate::support::wedding::{self, Wedding};

/// A theme as the gallery and the landing page show it, in the page's language.
#[derive(Serialize)]
pub struct ThemeCard {
    slug: String,
    name: String,
    description: String,
    swatches: Vec<String>,
    /// Its half-size share card, drawn with the sample details.
    picture: String,
    demo: String,
    /// The packages that include it, cheapest first, by their names in the page's language.
    packages: Vec<String>,
    /// Whether every package sold includes it.
    in_every_package: bool,
}

impl ThemeCard {
    /// `themes` in the library's order, the default first.
    pub fn all_of<'a>(
        themes: impl IntoIterator<Item = &'a Theme>,
        lang: Lang,
        packages: &[Snapshot],
    ) -> laravel::Result<Vec<Self>> {
        themes
            .into_iter()
            .map(|theme| Self::of(theme, lang, packages))
            .collect()
    }

    fn of(theme: &Theme, lang: Lang, packages: &[Snapshot]) -> laravel::Result<Self> {
        let including: Vec<String> = packages
            .iter()
            .filter(|package| {
                package
                    .limits
                    .themes
                    .as_ref()
                    .is_none_or(|themes| themes.contains(&theme.slug))
            })
            .map(|package| lang.pick(&package.name_ar, &package.name_en).to_string())
            .collect();

        Ok(Self {
            name: pick(&theme.name, lang),
            description: pick(&theme.description, lang),
            swatches: theme.swatches.clone(),
            picture: card_url(&theme.slug, true)?,
            demo: lang.path(&format!("/templates/{}", theme.slug)),
            in_every_package: !packages.is_empty() && including.len() == packages.len(),
            packages: including,
            slug: theme.slug.clone(),
        })
    }
}

/// The gallery: every theme in the library, each with its picture, what it says of itself, the packages that
/// include it and a link to its demo.
pub async fn index(lang: Lang, auth: Auth<User>) -> laravel::Result<Response> {
    let packages = Package::on_sale().await?;

    Ok(marketing::render(
        lang,
        "Marketing/Templates",
        About {
            page: "/templates",
            title: lang.pick("تصاميم دعوات الزفاف · مرحب", "Wedding invitation designs · Marhab"),
            description: lang.pick(
                "تصاميم دعوات زفاف بالعربية والإنجليزية، لكلٍّ منها عرض حيّ بتفاصيل افتراضية. اختارا تصميماً وابدآ دعوتكما.",
                "Wedding invitation designs in Arabic and English, each with a live demo in made-up details. Choose one \
                 and start your invitation.",
            ),
            picture: None,
        },
        props! {
            lang => lang,
            signed_in => auth.user().await?.is_some(),
            other_language => lang.other().path("/templates"),
            themes => ThemeCard::all_of(themes::library(), lang, &packages)?,
        },
    )
    .into_response())
}

/// What a demo's guests' wall shows: made-up wishes, approved.
#[derive(Serialize)]
struct SampleWish {
    name: &'static str,
    message: Option<&'static str>,
    created_at: Timestamp,
    media: Option<()>,
}

/// The props every theme reads, as `Invitation.vue` passes them, and the demo's own bar.
#[derive(Serialize)]
struct DemoPage {
    lang: Lang,
    theme: String,
    name: String,
    wedding: Wedding,
    look: Look,
    photo: Option<String>,
    /// Empty for the first piece.
    music: Option<String>,
    approved_wishes: Vec<SampleWish>,
    own_wish: Option<()>,
    wish_media: Vec<MediaKind>,
    gallery: String,
    start: String,
    other_language: String,
}

/// A theme's live demo: the theme drawn with the sample details, as guests would see it, with forms that send
/// nothing. It reads no invitation, wish or entitlement and writes nothing.
pub async fn show(lang: Lang, Params(slug): Params<String>, request: Request) -> laravel::Result<Response> {
    let Some(theme) = themes::find(&slug) else {
        laravel::abort!(404);
    };
    // Only a full load draws the root view, which links the themes' faces; a visit from a platform page has none.
    if request.header("X-Inertia").is_some() {
        return Ok(inertia::location(request.full_url())?.into_response());
    }

    let name = pick(&theme.name, lang);
    let page = format!("/templates/{slug}");
    let title = match lang {
        Lang::Ar => format!("تصميم {name} · مرحب"),
        Lang::En => format!("{name} design · Marhab"),
    };
    let description = pick(&theme.description, lang);

    Ok(marketing::render(
        lang,
        "Marketing/Demo",
        About {
            page: &page,
            title: &title,
            description: &description,
            picture: Some(Picture {
                url: card_url(&slug, false)?,
                alt: title.clone(),
            }),
        },
        DemoPage {
            lang,
            theme: slug.clone(),
            name,
            wedding: wedding::sample(),
            look: theme.look(None),
            photo: None,
            music: None,
            approved_wishes: sample_wishes(lang),
            own_wish: None,
            wish_media: vec![MediaKind::Photo, MediaKind::Audio, MediaKind::Video],
            gallery: lang.path("/templates"),
            start: format!("{}&theme={slug}", starts::link("demo", lang)),
            other_language: lang.other().path(&page),
        },
    )
    .into_response())
}

/// Where a theme's demo card is served, at its current version: in full for link previews, or half-size.
fn card_url(slug: &str, half: bool) -> laravel::Result<String> {
    let version = ShareCard::demo(slug)?.map(|card| card.version).unwrap_or_default();
    let size = if half { "&size=half" } else { "" };

    Ok(format!("/templates/{slug}/card.jpg?v={version}{size}"))
}

fn sample_wishes(lang: Lang) -> Vec<SampleWish> {
    let wishes = match lang {
        Lang::Ar => [
            (
                "منى",
                "ألف مبروك يا سارة ويا يوسف، جعله الله زواجاً مباركاً وأيامكما كلها فرح.",
            ),
            ("عمر", "بالرفاء والبنين، ونراكما في القاعة إن شاء الله!"),
            ("ليلى", "فرحتي بكما لا توصف، ربنا يتمم لكما على خير."),
        ],
        Lang::En => [
            (
                "Mona",
                "Congratulations, Sara and Yousif! Wishing you a blessed marriage and many happy years.",
            ),
            ("Omar", "Mabrook to you both. See you at the hall!"),
            ("Layla", "So happy for you two. May it all go beautifully."),
        ],
    };
    let sent = ["2031-04-02T18:20:00Z", "2031-03-27T09:05:00Z", "2031-03-21T20:40:00Z"];

    wishes
        .into_iter()
        .zip(sent)
        .map(|((name, message), sent)| SampleWish {
            name,
            message: Some(message),
            created_at: sent.parse().expect("a sample wish's time reads"),
            media: None,
        })
        .collect()
}

fn pick(text: &Bilingual, lang: Lang) -> String {
    lang.pick(&text.ar, &text.en).to_string()
}
