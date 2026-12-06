use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::storage;
use laravel::validation::{ValidRequest, invalid};

use crate::models::{MediaKind, Wish, WishStatus};

pub const GUEST_WISH_ID_SESSION_KEY: &str = "guest_wish_id";

/// Room for the largest video plus the rest of the form.
pub const UPLOAD_LIMIT_MEGABYTES: usize = 64;

#[laravel::input]
#[validate(anyone)]
pub struct WishSubmission {
    #[validate(required, max_length(60))]
    pub name: String,
    #[validate(required, max_length(600))]
    pub message: String,
    pub media_kind: Option<MediaKind>,
    pub media: Option<UploadedFile>,
    #[serde(default = "public")]
    pub message_is_public: bool,
    #[serde(default = "public")]
    pub media_is_public: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct WishEdit {
    #[validate(required, max_length(60))]
    pub name: String,
    #[validate(required, max_length(600))]
    pub message: String,
    pub media_kind: Option<MediaKind>,
    pub media: Option<UploadedFile>,
    #[serde(default = "public")]
    pub message_is_public: bool,
    #[serde(default = "public")]
    pub media_is_public: bool,
}

/// A wish is public unless its guest says otherwise.
fn public() -> bool {
    true
}

/// A photo, voice note or video a guest attached, saved to disk.
pub struct StoredMedia {
    kind: MediaKind,
    path: String,
}

pub async fn store(session: Session, submission: ValidRequest<WishSubmission>) -> laravel::Result<Redirect> {
    let (submission, request) = submission.into_parts();

    allow_another_attempt(&request).await?;

    if own_wish(&session).await?.is_some() {
        invalid!(wish => "already_sent");
    }

    let media = store_media(submission.media_kind, submission.media, &request).await?;

    let wish = create!(Wish {
        name: submission.name,
        message: submission.message,
        status: WishStatus::Pending,
        media_kind: media.as_ref().map(|media| media.kind),
        media_path: media.map(|media| media.path),
        message_is_public: submission.message_is_public,
        media_is_public: submission.media_is_public,
    })
    .await?;

    session.put(GUEST_WISH_ID_SESSION_KEY, wish.id);
    inertia::flash("wish", "sent")?;

    Ok(Redirect::back())
}

pub async fn update(session: Session, edit: ValidRequest<WishEdit>) -> laravel::Result<Redirect> {
    let (edit, request) = edit.into_parts();

    allow_another_attempt(&request).await?;

    let Some(mut wish) = own_wish(&session).await? else {
        invalid!(wish => "not_editable");
    };

    let new_media = store_media(edit.media_kind, edit.media, &request).await?;
    let media_goes_public = edit.media_is_public && !wish.media_is_public;

    update!(wish {
        name: edit.name,
        message: edit.message,
        status: WishStatus::Pending,
        message_is_public: edit.message_is_public,
        media_is_public: edit.media_is_public,
    })
    .await?;

    // The couple have not reviewed an attachment for the wall while it was private...
    if media_goes_public {
        update!(wish {
            media_status: WishStatus::Pending
        })
        .await?;
    }

    if let Some(media) = new_media {
        replace_media(wish, media).await?;
    }

    inertia::flash("wish", "updated")?;

    Ok(Redirect::back())
}

/// The wish this browser session sent, if it still exists.
pub async fn own_wish(session: &Session) -> laravel::Result<Option<Wish>> {
    match session.get::<u64>(GUEST_WISH_ID_SESSION_KEY) {
        Some(id) => Wish::find(id).await,
        None => Ok(None),
    }
}

/// Delete a wish's media file and forget it, leaving the wish itself as it is.
pub async fn discard_media(mut wish: Wish) -> laravel::Result<()> {
    if let Some(path) = &wish.media_path {
        storage::delete(path).await?;
    }

    update!(wish {
        media_kind: None,
        media_path: None,
        media_status: WishStatus::Pending,
    })
    .await?;

    Ok(())
}

async fn store_media(
    kind: Option<MediaKind>,
    file: Option<UploadedFile>,
    request: &Request,
) -> laravel::Result<Option<StoredMedia>> {
    let Some(file) = file else {
        return Ok(None);
    };

    let Some(kind) = kind.filter(|kind| {
        file.content_type()
            .is_some_and(|content_type| kind.accepts(content_type))
    }) else {
        invalid!(media => "unsupported");
    };

    if file.size() > kind.max_megabytes() * 1024 * 1024 {
        invalid!(media => "too_large");
    }

    let uploads = format!("wish-media:{}", request.ip());

    if rate_limit::attempt(&uploads, Limit::per_hour(30)).await?.is_err() {
        invalid!(wish => "throttled");
    }

    let path = file.store("wishes").await?;

    Ok(Some(StoredMedia { kind, path }))
}

async fn replace_media(mut wish: Wish, media: StoredMedia) -> laravel::Result<()> {
    if let Some(previous) = &wish.media_path {
        storage::delete(previous).await?;
    }

    update!(wish {
        media_kind: Some(media.kind),
        media_path: Some(media.path),
        media_status: WishStatus::Pending,
    })
    .await?;

    Ok(())
}

async fn allow_another_attempt(request: &Request) -> laravel::Result<()> {
    let attempts = format!("wishes:{}", request.ip());

    if rate_limit::attempt(&attempts, Limit::per_minute(6)).await?.is_err() {
        invalid!(wish => "throttled");
    }

    Ok(())
}
