use laravel::prelude::*;
use laravel::storage;

use crate::http::handlers::wishes;
use crate::http::{CurrentInvitation, cache};
use crate::models::Wish;

/// Media is served to everyone once approved; before that, only to the guest who sent it. The couple see every
/// attachment from their dashboard.
pub async fn show(
    CurrentInvitation(invitation): CurrentInvitation,
    wish: Wish,
    session: Session,
) -> laravel::Result<Response> {
    let Some(path) = wish.media_path.as_ref().filter(|_| wish.invitation_id == invitation.id) else {
        return Err(laravel::abort(404));
    };

    let is_own_wish = wishes::own_wish(&session, &invitation)
        .await?
        .is_some_and(|own| own.id == wish.id);

    if !wish.has_public_media() && !is_own_wish {
        return Err(laravel::abort(404));
    }
    let cache = if wish.has_public_media() {
        cache::PRIVATE_BRIEFLY
    } else {
        cache::NO_STORE
    };

    Ok(storage::response(path)?.with_header("cache-control", cache))
}

pub async fn destroy(CurrentInvitation(invitation): CurrentInvitation, session: Session) -> laravel::Result<Redirect> {
    wishes::refuse_once_closed(&invitation)?;

    if let Some(wish) = wishes::own_wish(&session, &invitation).await? {
        wishes::discard_media(wish).await?;
    }

    Ok(Redirect::back())
}
