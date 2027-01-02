use laravel::inertia;
use laravel::prelude::*;

use crate::http::handlers::dashboard;
use crate::http::handlers::invitation::{self, Shown};
use crate::models::{Invitation, User};
use crate::support::themes;

#[laravel::query]
pub struct Preview {
    /// A theme the couple want to look at before choosing it for their guests.
    pub theme: Option<String>,
    /// Present to see what guests were last given, without what waits in the draft.
    pub published: Option<String>,
}

/// The invitation as guests will see it once it is next published or updated, in any theme, or as they see it now. The theme page frames it and sends it unsaved details.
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

    let allowance = invitation.allowance().await?;
    let guests_version = preview.published.is_some();
    let base = if guests_version {
        invitation.clone()
    } else {
        invitation.revised()
    };
    let theme = preview
        .theme
        .filter(|slug| themes::exists(slug))
        .unwrap_or_else(|| base.active_theme());
    let shown = if guests_version {
        Shown::to_guests(&invitation, theme, &allowance)
    } else {
        Shown {
            look: invitation.look_in_draft(&theme, &allowance),
            theme,
            wedding: invitation.wedding_in_draft(),
            photo_version: base.photo_version().map(str::to_string),
            music: invitation.music_in_draft(&allowance),
            waiting: invitation.waits_for_update() && !invitation.pending_changes().is_empty(),
        }
    };

    Ok(invitation::render(&invitation, shown, &allowance, None, None, true)
        .await?
        .into_response())
}
