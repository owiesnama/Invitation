use std::collections::BTreeMap;
use std::fs;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

/// Where themes live. Each folder holding a `theme.json` is a theme, named by its folder.
pub const LIBRARY: &str = "resources/js/themes";

pub const DEFAULT_THEME: &str = "gold";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bilingual {
    pub en: String,
    pub ar: String,
}

/// A theme's own description, written by its author in `theme.json`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Theme {
    #[serde(default)]
    pub slug: String,
    pub name: Bilingual,
    pub description: Bilingual,
    pub author: String,
    pub swatches: Vec<String>,
    #[serde(default)]
    pub settings: Settings,
}

/// The looks a theme's author offers: palettes and font pairs, each checked by them in both languages. The first of
/// each is the theme's default.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub palettes: Vec<Choice>,
    #[serde(default)]
    pub fonts: Vec<Choice>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Choice {
    pub key: String,
    pub name: Bilingual,
    /// The CSS custom properties it sets, over the theme's own.
    #[serde(default)]
    pub tokens: BTreeMap<String, String>,
    /// The colours the dashboard shows for a palette; the theme's swatches when left out.
    #[serde(default)]
    pub swatches: Vec<String>,
}

/// What an owner picked in a theme. A key the theme no longer offers reads as its default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Chosen {
    pub palette: Option<String>,
    pub font: Option<String>,
}

/// The palette and font pair in effect, with the tokens they set.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Look {
    pub palette: Option<String>,
    pub font: Option<String>,
    pub tokens: BTreeMap<String, String>,
}

/// The tokens a palette may set: the colours the shared components and every theme read.
pub const COLOUR_TOKENS: [&str; 13] = [
    "--color-paper",
    "--color-card",
    "--color-ink",
    "--color-muted",
    "--color-gold",
    "--color-gold-light",
    "--color-gold-wash",
    "--color-rose",
    "--color-rose-wash",
    "--color-line",
    "--color-field",
    "--color-sage",
    "--color-sage-wash",
];

/// The tokens a font pair may set.
pub const FONT_TOKENS: [&str; 4] = [
    "--font-display-en",
    "--font-display-ar",
    "--font-body-en",
    "--font-body-ar",
];

impl Theme {
    pub fn look(&self, chosen: Option<&Chosen>) -> Look {
        let palette = pick(
            &self.settings.palettes,
            chosen.and_then(|chosen| chosen.palette.as_ref()),
        );
        let font = pick(&self.settings.fonts, chosen.and_then(|chosen| chosen.font.as_ref()));

        Look {
            palette: palette.map(|choice| choice.key.clone()),
            font: font.map(|choice| choice.key.clone()),
            tokens: palette
                .into_iter()
                .chain(font)
                .flat_map(|choice| choice.tokens.clone())
                .collect(),
        }
    }

    pub fn offers_palette(&self, key: &str) -> bool {
        self.settings.palettes.iter().any(|choice| choice.key == key)
    }

    pub fn offers_font(&self, key: &str) -> bool {
        self.settings.fonts.iter().any(|choice| choice.key == key)
    }
}

impl Settings {
    /// Settings reach guests' pages as CSS and share cards as SVG, so only known tokens and plain values pass.
    pub fn check(&self) -> Result<(), String> {
        for (kind, choices, allowed) in [
            ("palette", &self.palettes, &COLOUR_TOKENS[..]),
            ("font pair", &self.fonts, &FONT_TOKENS[..]),
        ] {
            let mut keys = Vec::new();
            for choice in choices {
                if choice.key.is_empty() || keys.contains(&&choice.key) {
                    return Err(format!("a {kind} needs a key of its own, and `{}` is not", choice.key));
                }
                keys.push(&choice.key);

                for (token, value) in &choice.tokens {
                    // A dark palette on a light theme also turns native controls and scrollbars dark.
                    if kind == "palette" && token == "color-scheme" {
                        if !["light", "dark"].contains(&value.as_str()) {
                            return Err(format!(
                                "the palette `{}` sets `color-scheme` to neither light nor dark",
                                choice.key
                            ));
                        }
                        continue;
                    }
                    if !allowed.contains(&token.as_str()) {
                        return Err(format!("the {kind} `{}` sets `{token}`, which it may not", choice.key));
                    }
                    if !is_plain(value) {
                        return Err(format!(
                            "the {kind} `{}` gives `{token}` a value that is not plain",
                            choice.key
                        ));
                    }
                }
                if let Some(swatch) = choice.swatches.iter().find(|swatch| !is_plain(swatch)) {
                    return Err(format!(
                        "the {kind} `{}` has a swatch that is not plain: `{swatch}`",
                        choice.key
                    ));
                }
            }
        }

        Ok(())
    }
}

fn pick<'a>(choices: &'a [Choice], key: Option<&String>) -> Option<&'a Choice> {
    key.and_then(|key| choices.iter().find(|choice| &choice.key == key))
        .or_else(|| choices.first())
}

/// A colour or a list of font names: nothing that could end a declaration, a rule, an attribute or a tag, and no
/// open quote or bracket that would swallow the declarations after it.
fn is_plain(value: &str) -> bool {
    let mut depth = 0i32;
    for c in value.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        if depth < 0 {
            return false;
        }
    }

    !value.trim().is_empty()
        && depth == 0
        && value.matches('\'').count().is_multiple_of(2)
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || " #(),.%'-".contains(c))
}

/// Every theme in the library, the default first and the rest by name.
pub fn library() -> &'static [Theme] {
    static THEMES: OnceLock<Vec<Theme>> = OnceLock::new();

    THEMES.get_or_init(|| {
        let mut themes: Vec<Theme> = fs::read_dir(LIBRARY)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|folder| {
                let manifest = fs::read_to_string(folder.path().join("theme.json")).ok()?;
                let slug = folder.file_name().into_string().ok()?;

                match serde_json::from_str::<Theme>(&manifest)
                    .map_err(|error| error.to_string())
                    .and_then(|theme| theme.settings.check().map(|()| theme))
                {
                    Ok(theme) => Some(Theme { slug, ..theme }),
                    Err(error) => {
                        tracing::warn!("Skipping theme `{slug}`: its theme.json is not valid ({error}).");

                        None
                    }
                }
            })
            .collect();

        themes.sort_by_key(|theme| (theme.slug != DEFAULT_THEME, theme.slug.clone()));

        themes
    })
}

pub fn exists(slug: &str) -> bool {
    find(slug).is_some()
}

pub fn find(slug: &str) -> Option<&'static Theme> {
    library().iter().find(|theme| theme.slug == slug)
}

/// The theme by its slug, or the default theme for one the library no longer has.
pub fn find_or_default(slug: &str) -> &'static Theme {
    find(slug)
        .or_else(|| find(DEFAULT_THEME))
        .expect("the default theme is in the library")
}
