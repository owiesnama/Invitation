use laravel::auth::Auth;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::http::handlers::wishes;
use crate::models::{MediaKind, User, Wish, WishStatus};
use crate::support::share_card::ShareCard;
use crate::support::themes;
use crate::support::wedding::{self, Wedding};

#[derive(Serialize)]
struct Invitation {
    theme: String,
    /// The couple are looking at a theme from the admin panel, which may send unsaved details to show instead.
    previewing: bool,
    wedding: Wedding,
    approved_wishes: Vec<ApprovedWish>,
    own_wish: Option<OwnWish>,
}

#[derive(Serialize)]
struct ApprovedWish {
    name: String,
    /// Absent when only the attachment is public.
    message: Option<String>,
    created_at: Timestamp,
    media: Option<Media>,
}

#[derive(Serialize)]
struct OwnWish {
    name: String,
    message: String,
    status: WishStatus,
    message_is_public: bool,
    media_is_public: bool,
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

#[laravel::query]
pub struct Preview {
    /// A theme the couple want to look at before choosing it for their guests.
    pub theme: Option<String>,
}

pub async fn show(session: Session, auth: Auth<User>, Query(preview): Query<Preview>) -> laravel::Result<Page> {
    let (theme, previewing) = match preview.theme.filter(|slug| themes::exists(slug)) {
        Some(previewed) if auth.check().await? => (previewed, true),
        _ => (themes::active().await?, false),
    };
    let wedding = wedding::current().await?;
    let link_preview = wedding.link_preview();
    let share_card = ShareCard::of(&theme, &wedding)?.version;

    let approved_wishes = Wish::query()
        .filter(
            (Wish::message_is_public.eq(true) & Wish::status.eq(WishStatus::Approved))
                | (Wish::media_is_public.eq(true) & Wish::media_status.eq(WishStatus::Approved)),
        )
        .order_by(Wish::created_at.desc())
        .order_by(Wish::id.desc())
        .limit(500)
        .get()
        .await?
        .into_iter()
        .filter(|wish| wish.has_public_message() || wish.has_public_media())
        .map(|wish| ApprovedWish {
            media: Media::of(&wish).filter(|_| wish.has_public_media()),
            message: wish.has_public_message().then_some(wish.message),
            name: wish.name,
            created_at: wish.created_at,
        })
        .collect::<Vec<_>>();

    let own_wish = wishes::own_wish(&session).await?.map(|wish| OwnWish {
        media: Media::of(&wish),
        message_is_public: wish.message_is_public,
        media_is_public: wish.media_is_public,
        name: wish.name,
        message: wish.message,
        status: wish.status,
    });

    Ok(inertia::render(
        "Invitation",
        Invitation {
            theme,
            previewing,
            wedding,
            approved_wishes,
            own_wish,
        },
    )
    .with_view_data("link_preview", link_preview)
    .with_view_data("share_card_version", share_card))
}
