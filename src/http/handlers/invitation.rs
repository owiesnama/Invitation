use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::view::View;
use serde::Serialize;

use crate::http::handlers::wishes::GUEST_WISH;
use crate::models::{Wish, WishStatus};

#[derive(Serialize)]
struct WallWish {
    name: String,
    message: String,
    created_at: Timestamp,
}

#[derive(Serialize)]
struct GuestWish {
    name: String,
    message: String,
    status: WishStatus,
}

pub async fn show(session: Session) -> laravel::Result<View> {
    let wall: Vec<WallWish> = Wish::query()
        .filter(Wish::status.eq(WishStatus::Approved))
        .order_by(Wish::created_at.desc())
        .order_by(Wish::id.desc())
        .limit(500)
        .get()
        .await?
        .into_iter()
        .map(|wish| WallWish {
            name: wish.name,
            message: wish.message,
            created_at: wish.created_at,
        })
        .collect();

    let mine = match session.get::<u64>(GUEST_WISH) {
        Some(id) => Wish::find(id).await?,
        None => None,
    }
    .map(|wish| GuestWish {
        name: wish.name,
        message: wish.message,
        status: wish.status,
    });

    Ok(view("invitation", data! { wall, mine }))
}
