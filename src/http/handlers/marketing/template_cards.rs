use laravel::prelude::*;
use laravel::storage;

use crate::http::cache;
use crate::support::share_card::{ShareCard, Size};

#[laravel::query]
pub struct CardQuery {
    pub v: Option<String>,
    /// `half` for the gallery's picture; anything else is the full card, for link previews.
    pub size: Option<String>,
}

/// A theme's demo card, drawn once with the sample details and kept until the theme's card changes.
pub async fn show(Params(theme): Params<String>, Query(query): Query<CardQuery>) -> laravel::Result<Response> {
    let Some(card) = ShareCard::demo(&theme)? else {
        laravel::abort!(404);
    };
    let size = match query.size.as_deref() {
        Some("half") => Size::Half,
        _ => Size::Full,
    };
    let path = card.store_demo(size).await?;

    Ok(cache::versioned(
        storage::response(&path)?,
        query.v.as_deref(),
        &card.version,
    ))
}
