use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::dashboard::{self, settings};
use crate::models::{Invitation, InvitationStatus, User};
use crate::support::hosts::Hosts;

/// Puts the invitation away: guests can't open it, and its owner keeps it and its wishes.
pub async fn store(Authenticated(user): Authenticated<User>, mut invitation: Invitation) -> laravel::Result<Redirect> {
    dashboard::authorize(&user, &invitation).await?;
    if Hosts::current().is_kept(&invitation.slug) {
        laravel::abort!(403);
    }
    if invitation.status == InvitationStatus::Archived {
        invalid!(publication => "archived");
    }

    invitation.move_to(InvitationStatus::Archived).await?;
    inertia::flash("state", "archived")?;

    Ok(redirect!(settings::show, &invitation))
}

/// Brings an archived invitation back, unpublished, for its owner to publish again when it's ready.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut invitation: Invitation,
) -> laravel::Result<Redirect> {
    dashboard::authorize(&user, &invitation).await?;
    if invitation.status != InvitationStatus::Archived {
        invalid!(publication => "not_archived");
    }

    invitation.move_to(InvitationStatus::Unpublished).await?;
    inertia::flash("state", "restored")?;

    Ok(redirect!(settings::show, &invitation))
}
