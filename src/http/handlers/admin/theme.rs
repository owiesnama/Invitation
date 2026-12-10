use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::support::{share_card, themes, wedding};

#[laravel::input]
#[validate(authenticated)]
pub struct ThemeChoice {
    #[validate(required)]
    pub theme: String,
}

pub async fn edit() -> laravel::Result<Page> {
    Ok(inertia::render(
        "Admin/Theme",
        props! {
            themes => themes::library(),
            active_theme => themes::active().await?,
            wedding => wedding::current().await?,
        },
    ))
}

pub async fn update(Valid(choice): Valid<ThemeChoice>) -> laravel::Result<Redirect> {
    if !themes::exists(&choice.theme) {
        invalid!(theme => "unknown");
    }

    themes::activate(&choice.theme).await?;
    share_card::refresh(&choice.theme, &wedding::current().await?).await?;
    inertia::flash("theme", "activated")?;

    Ok(Redirect::back())
}
