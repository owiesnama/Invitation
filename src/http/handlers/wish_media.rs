use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};

use crate::http::handlers::wishes::{self, GUEST_WISH_ID_SESSION_KEY};
use crate::models::{User, Wish};

/// Media is served to everyone once approved; before that, only to the guest who sent it and to the couple.
pub async fn show(wish: Wish, session: Session, auth: Auth<User>) -> laravel::Result<FileResponse> {
    let Some(path) = &wish.media_path else {
        return Err(laravel::abort(404));
    };

    let is_own_wish = session.get::<u64>(GUEST_WISH_ID_SESSION_KEY) == Some(wish.id);

    if !wish.has_public_media() && !is_own_wish && !auth.check().await? {
        return Err(laravel::abort(404));
    }

    storage::response(path)
}

pub async fn destroy(session: Session) -> laravel::Result<Redirect> {
    if let Some(wish) = wishes::own_wish(&session).await? {
        wishes::discard_media(wish).await?;
    }

    Ok(Redirect::back())
}
