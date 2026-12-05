use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::http::handlers::wishes;
use crate::models::{Wish, WishStatus};
use crate::support::wedding::{self, Wedding};

#[derive(Serialize)]
struct Invitation {
    wedding: Wedding,
    approved_wishes: Vec<ApprovedWish>,
    own_wish: Option<OwnWish>,
}

#[derive(Serialize)]
struct ApprovedWish {
    name: String,
    message: String,
    created_at: Timestamp,
}

#[derive(Serialize)]
struct OwnWish {
    name: String,
    message: String,
    status: WishStatus,
}

pub async fn show(session: Session) -> laravel::Result<Page> {
    let approved_wishes = Wish::query()
        .filter(Wish::status.eq(WishStatus::Approved))
        .order_by(Wish::created_at.desc())
        .order_by(Wish::id.desc())
        .limit(500)
        .get()
        .await?
        .into_iter()
        .map(|wish| ApprovedWish {
            name: wish.name,
            message: wish.message,
            created_at: wish.created_at,
        })
        .collect();

    let own_wish = wishes::own_wish(&session).await?.map(|wish| OwnWish {
        name: wish.name,
        message: wish.message,
        status: wish.status,
    });

    Ok(inertia::render(
        "Invitation",
        Invitation {
            wedding: wedding::details(),
            approved_wishes,
            own_wish,
        },
    ))
}
