use crate::http::handlers::dashboard::{InvitationSummary, wishes};
use crate::models::{Invitation, User};
use laravel::inertia::{self, props};
use laravel::prelude::*;

/// The invitations the signed-in account owns; with only one, there is nothing to choose, so it opens.
#[laravel::auth::page(home)]
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let invitations = user
        .invitations()
        .order_by(Invitation::created_at.desc())
        .order_by(Invitation::id.desc())
        .get()
        .await?;

    if let [only] = invitations.as_slice() {
        return Ok(redirect!(wishes::index, only).into_response());
    }

    let invitations: Vec<InvitationSummary> = invitations.iter().map(InvitationSummary::of).collect();

    Ok(inertia::render("Dashboard/Invitations", props! { invitations }).into_response())
}
