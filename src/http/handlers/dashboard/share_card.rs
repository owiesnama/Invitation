use laravel::prelude::*;
use laravel::storage;

use crate::http::cache;
use crate::http::handlers::dashboard;
use crate::http::handlers::dashboard::preview::Preview;
use crate::models::{Invitation, User};
use crate::support::share_card::ShareCard;
use crate::support::themes;

/// The invitation's card in any theme, drawn from its saved details.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    invitation: Invitation,
    Query(preview): Query<Preview>,
) -> laravel::Result<Response> {
    dashboard::authorize(&user, &invitation).await?;

    let theme = preview
        .theme
        .filter(|slug| themes::exists(slug))
        .unwrap_or_else(|| invitation.active_theme());
    let wedding = invitation.wedding();
    let path = ShareCard::of(
        invitation.id,
        &theme,
        &wedding,
        &invitation.look(&theme, &invitation.allowance().await?),
    )?
    .store(&wedding)
    .await?;

    Ok(storage::response(&path)?.with_header("cache-control", cache::NO_STORE))
}
