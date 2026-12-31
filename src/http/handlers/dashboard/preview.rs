use laravel::inertia::Page;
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
) -> laravel::Result<Page> {
    dashboard::authorize(&user, &invitation).await?;

    let theme = preview
        .theme
        .filter(|slug| themes::exists(slug))
        .unwrap_or_else(|| invitation.active_theme());

    invitation::render(&invitation, theme, invitation.wedding(), None, None, true).await
}
