use laravel::inertia;
use laravel::prelude::*;

use crate::models::{Invitation, InvitationPolicy};

/// Whether guests may answer; the couple may change it in any state of the invitation.
#[laravel::input]
#[validate(authorize(InvitationPolicy::update, route("invitation")))]
pub struct RsvpSettings {
    #[validate(required)]
    pub takes_rsvps: bool,
}

pub async fn update(mut invitation: Invitation, Valid(settings): Valid<RsvpSettings>) -> laravel::Result<Redirect> {
    invitation.take_rsvps(settings.takes_rsvps).await?;
    let flash = match (settings.takes_rsvps, invitation.is_public()) {
        (false, _) => "off",
        (true, true) => "on",
        (true, false) => "on_once_published",
    };
    inertia::flash("rsvps", flash)?;

    Ok(Redirect::back())
}
