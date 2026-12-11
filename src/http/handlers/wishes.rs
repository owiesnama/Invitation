use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::storage;
use laravel::validation::{ValidRequest, invalid};

use crate::http::CurrentInvitation;
use crate::models::{Invitation, MediaKind, Wish, WishStatus};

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

pub async fn store(
    CurrentInvitation(invitation): CurrentInvitation,
    session: Session,
    submission: ValidRequest<WishSubmission>,
) -> laravel::Result<Redirect> {
    let (submission, request) = submission.into_parts();

    allow_another_attempt(&invitation, &request).await?;

    if own_wish(&session, &invitation).await?.is_some() {
        invalid!(wish => "already_sent");
    }

    let media = store_media(&invitation, submission.media_kind, submission.media, &request).await?;

    let wish = create!(invitation.wishes() {
        name: submission.name,
        message: submission.message,
        status: WishStatus::Pending,
        media_kind: media.as_ref().map(|media| media.kind),
        media_path: media.map(|media| media.path),
        message_is_public: submission.message_is_public,
        media_is_public: submission.media_is_public,
    })
    .await?;

    session.put(&own_wish_key(&invitation), wish.id);
    inertia::flash("wish", "sent")?;

    Ok(Redirect::back())
}

pub async fn update(
    CurrentInvitation(invitation): CurrentInvitation,
    session: Session,
    edit: ValidRequest<WishEdit>,
) -> laravel::Result<Redirect> {
    let (edit, request) = edit.into_parts();

    allow_another_attempt(&invitation, &request).await?;

    let Some(mut wish) = own_wish(&session, &invitation).await? else {
        invalid!(wish => "not_editable");
    };

    let new_media = store_media(&invitation, edit.media_kind, edit.media, &request).await?;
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

/// The wish this browser session sent to the invitation, if it still exists.
pub async fn own_wish(session: &Session, invitation: &Invitation) -> laravel::Result<Option<Wish>> {
    match session.get::<u64>(&own_wish_key(invitation)) {
        Some(id) => invitation.wishes().filter(Wish::id.eq(id)).first().await,
        None => Ok(None),
    }
}

/// Where the session keeps the guest's own wish. Each invitation's host has its own session already; the key keeps
/// them apart even if a session ever reached another invitation.
pub fn own_wish_key(invitation: &Invitation) -> String {
    format!("guest_wish.{}", invitation.id)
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
    invitation: &Invitation,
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

    let uploads = format!("wish-media:{}:{}", invitation.id, request.ip());

    if rate_limit::attempt(&uploads, Limit::per_hour(30)).await?.is_err() {
        invalid!(wish => "throttled");
    }

    let path = file.store(format!("invitations/{}/wishes", invitation.id)).await?;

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

async fn allow_another_attempt(invitation: &Invitation, request: &Request) -> laravel::Result<()> {
    let attempts = format!("wishes:{}:{}", invitation.id, request.ip());

    if rate_limit::attempt(&attempts, Limit::per_minute(6)).await?.is_err() {
        invalid!(wish => "throttled");
    }

    Ok(())
}
