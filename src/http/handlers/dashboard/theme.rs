use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::dashboard::{self, invitations};
use crate::models::{Invitation, InvitationPolicy, User};
use crate::support::{share_card, themes};

#[laravel::input]
#[validate(authorize(InvitationPolicy::update, route("invitation")))]
pub struct ThemeChoice {
    #[validate(required)]
    pub theme: String,
}

/// The theme page became the builder; old links and bookmarks still arrive.
pub async fn edit(Authenticated(user): Authenticated<User>, invitation: Invitation) -> laravel::Result<Redirect> {
    dashboard::authorize(&user, &invitation).await?;

    Ok(redirect!(invitations::edit, &invitation))
}

pub async fn update(mut invitation: Invitation, Valid(choice): Valid<ThemeChoice>) -> laravel::Result<Redirect> {
    if !themes::exists(&choice.theme) {
        invalid!(theme => "unknown");
    }
    // One that waits for an update may be tried first; updating is what the package decides.
    if !invitation.waits_for_update() && !invitation.allowance().await?.allows_theme(&choice.theme) {
        invalid!(theme => "package");
    }

    invitation.activate_theme(&choice.theme).await?;
    if !invitation.waits_for_update() {
        share_card::refresh(&invitation).await;
    }
    inertia::flash("theme", "activated")?;

    Ok(Redirect::back())
}
