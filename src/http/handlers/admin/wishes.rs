use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::storage;
use serde::Serialize;

use crate::models::{Wish, WishStatus};

#[laravel::query]
pub struct Filters {
    pub status: Option<WishStatus>,
    /// Messages their guests kept for the couple alone, which need no moderation.
    #[serde(default)]
    pub private: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Moderation {
    pub status: WishStatus,
}

#[derive(Serialize)]
struct Counts {
    all: u64,
    pending: u64,
    approved: u64,
    rejected: u64,
    private: u64,
}

#[laravel::auth::page(home)]
pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let mut query = Wish::query();

    if filters.private {
        query = query.filter(Wish::message_is_public.eq(false));
    } else if let Some(status) = filters.status {
        query = query.filter(Wish::message_is_public.eq(true) & Wish::status.eq(status));
    }

    let wishes = query
        .order_by(Wish::updated_at.desc())
        .order_by(Wish::id.desc())
        .get()
        .await?;

    let counts = Counts {
        all: Wish::query().count().await?,
        pending: count(WishStatus::Pending).await?,
        approved: count(WishStatus::Approved).await?,
        rejected: count(WishStatus::Rejected).await?,
        private: Wish::query().filter(Wish::message_is_public.eq(false)).count().await?,
    };

    Ok(inertia::render(
        "Admin/Wishes",
        props! { wishes, counts, status => filters.status, private => filters.private },
    ))
}

pub async fn update(mut wish: Wish, Valid(input): Valid<Moderation>) -> laravel::Result<Redirect> {
    update!(wish { status: input.status }).await?;

    Ok(Redirect::back())
}

pub async fn destroy(wish: Wish) -> laravel::Result<Redirect> {
    if let Some(path) = &wish.media_path {
        storage::delete(path).await?;
    }

    wish.delete().await?;

    Ok(Redirect::back())
}

async fn count(status: WishStatus) -> laravel::Result<u64> {
    Wish::query()
        .filter(Wish::message_is_public.eq(true) & Wish::status.eq(status))
        .count()
        .await
}
