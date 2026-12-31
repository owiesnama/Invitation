use laravel::inertia;
use laravel::prelude::*;

use crate::http::handlers::dashboard;
use crate::http::handlers::invitation;
use crate::models::{Invitation, User};
use crate::support::themes;

#[laravel::query]
pub struct Preview {
    /// A theme the couple want to look at before choosing it for their guests.
    pub theme: Option<String>,
}

/// The invitation as guests will see it, in any theme. The theme page frames it and sends it unsaved details.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    invitation: Invitation,
    Query(preview): Query<Preview>,
    request: Request,
) -> laravel::Result<Response> {
    dashboard::authorize(&user, &invitation).await?;

    // Only a full load draws the root view, which links the themes' faces; an Inertia visit, such as the one signing
    // in makes to the preview it was asked for, comes from a platform page, which has none...
    if request.header("X-Inertia").is_some() {
        return Ok(inertia::location(request.full_url())?.into_response());
    }

    let theme = preview
        .theme
        .filter(|slug| themes::exists(slug))
        .unwrap_or_else(|| invitation.active_theme());

    Ok(
        invitation::render(&invitation, theme, invitation.wedding(), None, None, true)
            .await?
            .into_response(),
    )
}
