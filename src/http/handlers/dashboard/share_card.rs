use laravel::prelude::*;
use laravel::storage;

use crate::http::cache;
use crate::http::handlers::dashboard;
use crate::models::{Invitation, User};
use crate::support::share_card::ShareCard;
use crate::support::themes;

#[laravel::query]
pub struct CardQuery {
    /// A theme the couple want to look at before choosing it for their guests.
    pub theme: Option<String>,
    /// The card's version, as the list of invitations links it.
    pub v: Option<String>,
}

/// The invitation's card in any theme, drawn from its saved details. Linked at its version, as the list does, the
/// owner's browser keeps it; otherwise, as the builder asks after each change, it has the palette
/// and font that wait in the draft and is never kept.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    invitation: Invitation,
    Query(query): Query<CardQuery>,
) -> laravel::Result<Response> {
    dashboard::authorize(&user, &invitation).await?;

    let theme = query
        .theme
        .filter(|slug| themes::exists(slug))
        .unwrap_or_else(|| invitation.active_theme());
    let allowance = invitation.allowance().await?;
    let look = match query.v {
        Some(_) => invitation.look(&theme, &allowance),
        None => invitation.look_in_draft(&theme, &allowance),
    };
    let wedding = invitation.wedding();
    let card = ShareCard::of(invitation.id, &theme, &wedding, &look)?;
    let path = card.store(&wedding).await?;
    let caching = if query.v.as_deref() == Some(card.version.as_str()) {
        cache::PRIVATE_IMMUTABLE
    } else {
        cache::NO_STORE
    };

    Ok(storage::response(&path)?.with_header("cache-control", caching))
}
