use crate::http::handlers::admin;
use crate::http::handlers::dashboard::{InvitationSummary, wishes};
use crate::models::{Invitation, User};
use laravel::inertia::{self, props};
use laravel::prelude::*;

/// The invitations the signed-in account owns; with only one, there is nothing to choose, so it opens. A new customer
/// owns none yet and is welcomed by name. Administrators own none, so their home is the administration instead.
#[laravel::auth::page(home)]
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    if user.is_admin() {
        return Ok(redirect!(admin::show).into_response());
    }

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

    Ok(inertia::render("Dashboard/Invitations", props! { invitations, customer => user.name }).into_response())
}
