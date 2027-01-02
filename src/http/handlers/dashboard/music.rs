use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Invitation, InvitationPolicy};

/// The pieces in `resources/js/invitation/music.ts`, and `none` for an invitation without music.
#[laravel::input]
#[validate(authorize(InvitationPolicy::update, route("invitation")))]
pub struct MusicChoice {
    #[validate(required, one_of(["nahawand", "ajam", "hijaz", "music-box", "none"]))]
    pub music: String,
}

pub async fn update(mut invitation: Invitation, Valid(choice): Valid<MusicChoice>) -> laravel::Result<Redirect> {
    // Turning it off is always possible. A piece that waits for an update may be tried first.
    if choice.music != "none" && !invitation.waits_for_update() && !invitation.allowance().await?.allows_music() {
        invalid!(music => "package");
    }

    invitation.choose_music(&choice.music).await?;
    inertia::flash("music", "saved")?;

    Ok(Redirect::back())
}
