use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::http::handlers::wishes;
use crate::models::{MediaKind, Wish, WishStatus};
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
    media: Option<Media>,
}

#[derive(Serialize)]
struct OwnWish {
    name: String,
    message: String,
    status: WishStatus,
    media: Option<Media>,
}

#[derive(Serialize)]
struct Media {
    kind: MediaKind,
    url: String,
    status: WishStatus,
}

impl Media {
    fn of(wish: &Wish) -> Option<Self> {
        wish.media_path.as_ref()?;

        Some(Self {
            kind: wish.media_kind?,
            // The version keeps a replaced file from being served out of the browser's cache...
            url: format!("/wishes/{}/media?v={}", wish.id, wish.updated_at.as_second()),
            status: wish.media_status,
        })
    }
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
            media: Media::of(&wish).filter(|_| wish.has_public_media()),
            name: wish.name,
            message: wish.message,
            created_at: wish.created_at,
        })
        .collect();

    let own_wish = wishes::own_wish(&session).await?.map(|wish| OwnWish {
        media: Media::of(&wish),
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
