use std::fs;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::models::Setting;

/// Where themes live. Each folder holding a `theme.json` is a theme, named by its folder.
pub const LIBRARY: &str = "resources/js/themes";
const ACTIVE_THEME_SETTING: &str = "theme";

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

                match serde_json::from_str::<Theme>(&manifest) {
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
    library().iter().any(|theme| theme.slug == slug)
}

/// The theme guests see: the couple's choice, or the default when they have made none or it has since been removed.
pub async fn active() -> laravel::Result<String> {
    let chosen = Setting::value_of(ACTIVE_THEME_SETTING).await?;

    Ok(chosen
        .filter(|slug| exists(slug))
        .unwrap_or_else(|| DEFAULT_THEME.to_string()))
}

pub async fn activate(slug: &str) -> laravel::Result<()> {
    Setting::remember(ACTIVE_THEME_SETTING, slug).await
}
