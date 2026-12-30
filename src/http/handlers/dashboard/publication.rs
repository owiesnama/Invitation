use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::dashboard;
use crate::models::{Invitation, InvitationStatus, User};
use crate::support::hosts::Hosts;

/// Puts the invitation before its guests, once nothing keeps it from them.
pub async fn store(Authenticated(user): Authenticated<User>, mut invitation: Invitation) -> laravel::Result<Redirect> {
    dashboard::authorize(&user, &invitation).await?;

    match invitation.status {
        InvitationStatus::Published if !invitation.is_expired() => return Ok(Redirect::back()),
        InvitationStatus::Archived => invalid!(status => "archived"),
        _ => {}
    }
    if let Some(problem) = invitation.publishing_problems().first() {
        invalid!(status => *problem);
    }

    invitation.move_to(InvitationStatus::Published).await?;
    inertia::flash("state", "published")?;

    Ok(Redirect::back())
}

/// Takes the invitation away from its guests until its owner publishes it again; its wishes stay.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut invitation: Invitation,
) -> laravel::Result<Redirect> {
    dashboard::authorize(&user, &invitation).await?;
    // Its guests reach it at a domain the configuration gives it, so only the operator takes it offline.
    if Hosts::current().is_kept(&invitation.slug) {
        laravel::abort!(403);
    }
    if invitation.status != InvitationStatus::Published {
        return Ok(Redirect::back());
    }

    invitation.move_to(InvitationStatus::Unpublished).await?;
    inertia::flash("state", "unpublished")?;

    Ok(Redirect::back())
}
