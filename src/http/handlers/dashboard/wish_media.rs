use laravel::model::update;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};

use crate::http::handlers::dashboard;
use crate::http::handlers::dashboard::wishes::Moderation;
use crate::models::{Invitation, User, Wish};

/// Any attachment of the invitation's wishes, approved or not, private or not: the couple see them all.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    invitation: Invitation,
    wish: Wish,
) -> laravel::Result<FileResponse> {
    dashboard::authorize(&user, &invitation).await?;

    let Some(path) = &wish.media_path else {
        return Err(laravel::abort(404));
    };

    storage::response(path)
}

pub async fn update(mut wish: Wish, Valid(moderation): Valid<Moderation>) -> laravel::Result<Redirect> {
    update!(wish {
        media_status: moderation.status
    })
    .await?;

    Ok(Redirect::back())
}
