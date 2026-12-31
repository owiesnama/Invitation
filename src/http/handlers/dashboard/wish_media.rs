use laravel::model::update;
use laravel::prelude::*;
use laravel::storage;

use crate::http::cache;
use crate::http::handlers::dashboard;
use crate::http::handlers::dashboard::wishes::Moderation;
use crate::models::{Invitation, User, Wish};

/// Any attachment of the invitation's wishes, approved or not, private or not: the couple see them all.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    invitation: Invitation,
    wish: Wish,
) -> laravel::Result<Response> {
    dashboard::authorize(&user, &invitation).await?;

    let Some(path) = &wish.media_path else {
        return Err(laravel::abort(404));
    };

    Ok(storage::response(path)?.with_header("cache-control", cache::NO_STORE))
}

pub async fn update(mut wish: Wish, Valid(moderation): Valid<Moderation>) -> laravel::Result<Redirect> {
    update!(wish {
        media_status: moderation.status
    })
    .await?;

    Ok(Redirect::back())
}
