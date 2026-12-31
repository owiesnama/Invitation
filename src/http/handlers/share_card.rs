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
    let card = ShareCard::current(&invitation).await?;
    let path = card.store(&invitation.wedding()).await?;

    Ok(cache::versioned(
        storage::response(&path)?,
        version.v.as_deref(),
        &card.version,
    ))
}
