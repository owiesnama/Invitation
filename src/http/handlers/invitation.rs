use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::http::handlers::wishes::GUEST_WISH;
use crate::models::{Wish, WishStatus};
use crate::support::wedding::{self, Wedding};

#[derive(Serialize)]
struct Invitation {
    wedding: Wedding,
    wall: Vec<WallWish>,
    mine: Option<GuestWish>,
}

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

pub async fn show(session: Session) -> laravel::Result<Page> {
    let wall = Wish::query()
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

    Ok(inertia::render(
        "Invitation",
        Invitation {
            wedding: wedding::details(),
            wall,
            mine,
        },
    ))
}
