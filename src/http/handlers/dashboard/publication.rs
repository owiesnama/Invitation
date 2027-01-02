use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::dashboard::{self, overviews};
use crate::models::{Invitation, InvitationStatus, SiteCount, SiteEvent, User};
use crate::support::hosts::Hosts;
use crate::support::share_card;

/// Puts the invitation before its guests with everything that waits in its draft, once nothing keeps it from them.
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

    // No column keeps when an invitation was first published, so the count is taken as it leaves its draft.
    let first = invitation.status == InvitationStatus::Draft;
    invitation.publish().await?;
    share_card::refresh(&invitation).await;
    if first {
        SiteCount::record(SiteEvent::Publish, "", None, "").await;
    }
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
