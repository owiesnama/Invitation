use laravel::prelude::*;
use laravel::storage;

use crate::http::CurrentInvitation;
use crate::http::cache::{self, Version};
use crate::support::share_card::ShareCard;

/// The card for the theme and details guests see.
pub async fn show(
    CurrentInvitation(invitation): CurrentInvitation,
    Query(version): Query<Version>,
) -> laravel::Result<Response> {
    let wedding = invitation.wedding();
    let theme = invitation.active_theme();
    let card = ShareCard::of(
        invitation.id,
        &theme,
        &wedding,
        &invitation.look(&theme, &invitation.allowance().await?),
    )?;
    let path = card.store(&wedding).await?;

    Ok(cache::versioned(
        storage::response(&path)?,
        version.v.as_deref(),
        &card.version,
    ))
}
