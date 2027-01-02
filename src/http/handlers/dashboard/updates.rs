use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::dashboard;
use crate::models::{Invitation, User};
use crate::support::share_card;

/// Gives guests everything the owner changed since they last got the invitation: the stored draft, never the request's
/// body. Nothing is applied unless all of it can be.
pub async fn store(Authenticated(user): Authenticated<User>, mut invitation: Invitation) -> laravel::Result<Redirect> {
    dashboard::authorize(&user, &invitation).await?;

    if !invitation.waits_for_update() {
        invalid!(update => "not_published");
    }
    if invitation.draft.is_some()
        && let Some(problem) = invitation.details_problem()
    {
        invalid!(update => problem);
    }
    if let Some(excluded) = invitation.excluded_changes(&invitation.allowance().await?).first() {
        invalid!(update => *excluded);
    }

    invitation.apply_draft().await?;
    share_card::refresh(&invitation).await;
    inertia::flash("update", "applied")?;

    Ok(Redirect::back())
}
