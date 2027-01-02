use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Invitation, InvitationPolicy};
use crate::support::share_card;
use crate::support::themes::{self, Chosen};

/// A palette and a font pair from those the chosen theme offers.
#[laravel::input]
#[validate(authorize(InvitationPolicy::update, route("invitation")))]
pub struct LookChoice {
    pub palette: Option<String>,
    pub font: Option<String>,
}

pub async fn update(mut invitation: Invitation, Valid(choice): Valid<LookChoice>) -> laravel::Result<Redirect> {
    let theme = themes::find_or_default(&invitation.revised().active_theme());

    if choice.palette.as_deref().is_some_and(|key| !theme.offers_palette(key)) {
        invalid!(palette => "unknown");
    }
    if choice.font.as_deref().is_some_and(|key| !theme.offers_font(key)) {
        invalid!(font => "unknown");
    }
    // Without looks in the package, only the theme's own may be chosen, so going back is always possible. Ones that
    // wait for an update may be tried first; updating is what the package decides.
    if !invitation.waits_for_update() && !invitation.allowance().await?.allows_looks() {
        let own = theme.look(None);
        if choice
            .palette
            .as_ref()
            .is_some_and(|key| Some(key) != own.palette.as_ref())
        {
            invalid!(palette => "package");
        }
        if choice.font.as_ref().is_some_and(|key| Some(key) != own.font.as_ref()) {
            invalid!(font => "package");
        }
    }

    // A field left out keeps what was picked before in this theme.
    let before = invitation
        .revised()
        .chosen_looks()
        .remove(&theme.slug)
        .unwrap_or_default();
    let chosen = Chosen {
        palette: choice.palette.or(before.palette),
        font: choice.font.or(before.font),
    };
    invitation.choose_look(&theme.slug, chosen).await?;
    if !invitation.waits_for_update() {
        share_card::refresh(&invitation).await;
    }
    inertia::flash("look", "saved")?;

    Ok(Redirect::back())
}
