use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::dashboard::{self, overviews};
use crate::models::{Invitation, InvitationStatus, User};
use crate::support::hosts::Hosts;

/// Puts the invitation before its guests, once nothing keeps it from them.
pub async fn store(Authenticated(user): Authenticated<User>, mut invitation: Invitation) -> laravel::Result<Redirect> {
    dashboard::authorize(&user, &invitation).await?;

    match invitation.status {
        InvitationStatus::Published if !invitation.is_expired() => invalid!(publication => "published"),
        InvitationStatus::Archived => invalid!(publication => "archived"),
        _ => {}
    }
    if let Some(problem) = invitation.publishing_problems(&invitation.allowance().await?).first() {
        invalid!(publication => *problem);
    }

    invitation.move_to(InvitationStatus::Published).await?;
    inertia::flash("state", "published")?;

    Ok(redirect!(overviews::show, &invitation))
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
        invalid!(publication => "not_published");
    }

    invitation.move_to(InvitationStatus::Unpublished).await?;
    inertia::flash("state", "unpublished")?;

    Ok(redirect!(overviews::show, &invitation))
}
