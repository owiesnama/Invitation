use laravel::inertia::{self, props};
use laravel::model::update;
use laravel::prelude::*;
use serde::Serialize;

use crate::http::handlers::dashboard::{self, InvitationSummary};
use crate::http::handlers::wishes;
use crate::models::{Invitation, InvitationPolicy, User, Wish, WishStatus};

/// Which wishes the couple look at; a value that doesn't read shows them all.
#[laravel::query]
pub struct Filters {
    pub status: Option<WishStatus>,
    /// Messages their guests kept for the couple alone, which need no moderation.
    #[default]
    pub private: bool,
    /// Wishes with a photo, voice note or video.
    #[default]
    pub with_media: bool,
    /// A part of the name or the message.
    #[validate(max_length(100))]
    pub q: Option<String>,
}

#[laravel::input]
#[validate(authorize(InvitationPolicy::update, route("invitation")))]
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
    /// Wishes with a photo, voice note or video.
    with_media: u64,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    invitation: Invitation,
    Query(filters): Query<Filters>,
) -> laravel::Result<Response> {
    dashboard::authorize(&user, &invitation).await?;

    let q = dashboard::search_term(&filters.q);
    let mut query = invitation
        .wishes()
        .filter(filters.with_media.then(|| Wish::media_path.is_not_null()))
        .filter(q.map(|q| Wish::name.contains(q) | Wish::message.contains(q)));

    if filters.private {
        query = query.filter(Wish::message_is_public.eq(false));
    } else if let Some(status) = filters.status {
        query = query.filter(Wish::message_is_public.eq(true) & Wish::status.eq(status));
    }

    let wishes = query
        .order_by(Wish::updated_at.desc())
        .order_by(Wish::id.desc())
        .paginate(20)
        .await?
        .with_query_string()
        .on_each_side(1);
    if let Some(last) = dashboard::past_the_last(&wishes) {
        return Ok(last.into_response());
    }

    let counts = Counts {
        all: invitation.wishes().count().await?,
        pending: count(&invitation, WishStatus::Pending).await?,
        approved: count(&invitation, WishStatus::Approved).await?,
        rejected: count(&invitation, WishStatus::Rejected).await?,
        private: invitation
            .wishes()
            .filter(Wish::message_is_public.eq(false))
            .count()
            .await?,
        with_media: invitation
            .wishes()
            .filter(Wish::media_path.is_not_null())
            .count()
            .await?,
    };
    Ok(inertia::render(
        "Dashboard/Wishes",
        props! {
            customer => &user.name,
            invitation => InvitationSummary::of(&invitation),
            wishes,
            counts,
            time_zone => invitation.wedding().shown_time_zone(),
            status => filters.status,
            private => filters.private,
            with_media => filters.with_media,
            q => q.unwrap_or_default(),
        },
    )
    .into_response())
}

pub async fn update(mut wish: Wish, Valid(input): Valid<Moderation>) -> laravel::Result<Redirect> {
    update!(wish { status: input.status }).await?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    invitation: Invitation,
    wish: Wish,
) -> laravel::Result<Redirect> {
    dashboard::authorize(&user, &invitation).await?;

    let media_path = wish.media_path.clone();
    wish.delete().await?;

    if let Some(path) = media_path {
        wishes::delete_unused(&path).await;
    }

    Ok(Redirect::back())
}

/// The invitation's wishes shown to guests in `status`, or waiting to be.
pub async fn count(invitation: &Invitation, status: WishStatus) -> laravel::Result<u64> {
    invitation
        .wishes()
        .filter(Wish::message_is_public.eq(true) & Wish::status.eq(status))
        .count()
        .await
}
