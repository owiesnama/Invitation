use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::storage;
use laravel::str;
use laravel::validation::{ValidRequest, invalid};

use crate::http::CurrentInvitation;
use crate::models::{Allowance, Invitation, MediaKind, Wish, WishStatus};
use crate::support::media::{self, Verdict};
use crate::support::photos::{Photo, PhotoError};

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
    /// Its size on disk: a voice note's or video's as sent, a photo's as the JPEG it became.
    bytes: u64,
}

pub async fn store(
    CurrentInvitation(invitation): CurrentInvitation,
    session: Session,
    submission: ValidRequest<WishSubmission>,
) -> laravel::Result<Redirect> {
    let (submission, request) = submission.into_parts();

    refuse_once_closed(&invitation)?;
    allow_another_attempt(&invitation, &request).await?;

    if own_wish(&session, &invitation).await?.is_some() {
        invalid!(wish => "already_sent");
    }
    let allowance = invitation.allowance().await?;
    // Two guests sending at once may pass the limit by one, which is fine for a soft one.
    if invitation.wishes_full(&allowance).await? {
        invalid!(wish => "full");
    }

    let media = store_media(
        &invitation,
        &allowance,
        submission.media_kind,
        submission.media,
        None,
        &request,
    )
    .await?;
    let media_path = media.as_ref().map(|media| media.path.clone());

    let wish = create!(invitation.wishes() {
        name: submission.name,
        message: submission.message,
        status: WishStatus::Pending,
        media_kind: media.as_ref().map(|media| media.kind),
        media_bytes: media.as_ref().map(|media| media.bytes),
        media_path: media.map(|media| media.path),
        message_is_public: submission.message_is_public,
        media_is_public: submission.media_is_public,
    })
    .await;

    let wish = match wish {
        Ok(wish) => wish,
        Err(error) => {
            if let Some(path) = media_path {
                delete_unused(&path).await;
            }
            return Err(error);
        }
    };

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

    refuse_once_closed(&invitation)?;
    allow_another_attempt(&invitation, &request).await?;

    let Some(mut wish) = own_wish(&session, &invitation).await? else {
        invalid!(wish => "not_editable");
    };

    // A guest may still change their own wish once the invitation is full, but not attach what the package excludes.
    let allowance = invitation.allowance().await?;
    // An attachment not yet measured counts as nothing, so its replacement must fit as a new file would.
    let replacing = wish.media_path.as_ref().map(|_| wish.media_bytes.unwrap_or(0));
    let new_media = store_media(
        &invitation,
        &allowance,
        edit.media_kind,
        edit.media,
        replacing,
        &request,
    )
    .await?;

    // The couple have reviewed neither a new attachment nor, for the wall, one that was private until now. Everything
    // changes in one write, so an attachment is never public and approved before it has been reviewed as such.
    let media_status = if new_media.is_some() || (edit.media_is_public && !wish.media_is_public) {
        WishStatus::Pending
    } else {
        wish.media_status
    };
    let replaced = new_media.as_ref().and(wish.media_path.clone());
    let (media_kind, media_path, media_bytes) = match &new_media {
        Some(media) => (Some(media.kind), Some(media.path.clone()), Some(media.bytes)),
        None => (wish.media_kind, wish.media_path.clone(), wish.media_bytes),
    };

    let saved = update!(wish {
        name: edit.name,
        message: edit.message,
        status: WishStatus::Pending,
        message_is_public: edit.message_is_public,
        media_is_public: edit.media_is_public,
        media_kind: media_kind,
        media_path: media_path,
        media_bytes: media_bytes,
        media_status: media_status,
    })
    .await;

    // The file the wish doesn't point to goes: the new upload if the wish couldn't be saved, else the one it replaced.
    if let Err(error) = saved {
        if let Some(media) = new_media {
            delete_unused(&media.path).await;
        }
        return Err(error);
    }
    if let Some(path) = replaced {
        delete_unused(&path).await;
    }

    inertia::flash("wish", "updated")?;

    Ok(Redirect::back())
}

/// The wish this browser session sent to the invitation, if it still exists.
pub async fn own_wish(session: &Session, invitation: &Invitation) -> laravel::Result<Option<Wish>> {
    if let Some(id) = session.get::<u64>(&own_wish_key(invitation)) {
        return invitation.wishes().filter(Wish::id.eq(id)).first().await;
    }

    // Guests who wrote before the site held more than one invitation keep their wish under the old key. Only the
    // invitation that site became can have such guests, and only its own wishes are found.
    if invitation.slug != Invitation::MOVED_IN {
        return Ok(None);
    }
    let Some(id) = session.get::<u64>(LEGACY_WISH_KEY) else {
        return Ok(None);
    };
    let wish = invitation.wishes().filter(Wish::id.eq(id)).first().await?;

    if let Some(wish) = &wish {
        session.forget(LEGACY_WISH_KEY);
        session.put(&own_wish_key(invitation), wish.id);
    }

    Ok(wish)
}

/// Once wishes have closed after the day, guests can't send, change or take back a wish; those already sent stay.
pub fn refuse_once_closed(invitation: &Invitation) -> laravel::Result<()> {
    if !invitation.wishes_open() {
        invalid!(wish => "closed");
    }

    Ok(())
}

/// Where the single-wedding site kept a guest's wish.
const LEGACY_WISH_KEY: &str = "guest_wish_id";

/// Where the session keeps the guest's own wish. Each invitation's host has its own session already; the key keeps
/// them apart even if a session ever reached another invitation.
pub fn own_wish_key(invitation: &Invitation) -> String {
    format!("guest_wish.{}", invitation.id)
}

/// Forget a wish's media and delete its file, leaving the wish itself as it is.
pub async fn discard_media(mut wish: Wish) -> laravel::Result<()> {
    let Some(path) = wish.media_path.clone() else {
        return Ok(());
    };

    update!(wish {
        media_kind: None,
        media_path: None,
        media_bytes: None,
        media_status: WishStatus::Pending,
    })
    .await?;

    delete_unused(&path).await;

    Ok(())
}

/// Delete a file no wish points to any more. Files are deleted only after the database has let go of them, so a
/// failure here leaves an unused file on disk rather than a wish whose attachment is gone; it is logged, not raised,
/// because the change it follows has already been saved.
pub async fn delete_unused(path: &str) {
    if let Err(error) = storage::delete(path).await {
        tracing::warn!("The unused attachment `{path}` could not be deleted ({error}) and is left on disk.");
    }
}

/// For one release the checks only log what they would refuse, so real phones' recordings can be seen to pass first.
async fn log_media_check(invitation: &Invitation, kind: MediaKind, file: &UploadedFile) {
    let content_type = file.content_type().unwrap_or("unknown");
    let what = match kind {
        MediaKind::Audio => "voice note",
        MediaKind::Video => "video",
        MediaKind::Photo => "photo",
    };
    // A check that breaks fails nothing either: the upload is still stored.
    match media::check_upload(file, kind).await {
        Ok(Verdict::Passes) => {}
        Ok(Verdict::Fails(problem)) => tracing::warn!(
            "Media check would refuse a {what} ({content_type}, {} bytes) on invitation {}: {problem}.",
            file.size(),
            invitation.id,
        ),
        Ok(Verdict::Unsure(reason)) => tracing::info!(
            "Media check could not tell a {what} ({content_type}, {} bytes) on invitation {}: {reason}.",
            file.size(),
            invitation.id,
        ),
        Err(error) => tracing::warn!(
            "Media check failed on a {what} ({content_type}, {} bytes) on invitation {}: {error}.",
            file.size(),
            invitation.id,
        ),
    }
}

async fn store_media(
    invitation: &Invitation,
    allowance: &Allowance,
    kind: Option<MediaKind>,
    file: Option<UploadedFile>,
    replacing: Option<u64>,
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
    // A voice note may be a soundless-picture MP4, so a video sent as one passes; it is only ever played as audio.
    if !allowance.allows_media(kind) {
        invalid!(media => "package");
    }

    let bytes = file.size();
    if bytes > allowance.upload_limit(kind) {
        invalid!(media => "too_large");
    }
    // Refused before the rate limit, so a guest told to send it without counts no upload; the wish's own attempts
    // are limited before this...
    if !invitation.has_room_for(allowance, bytes, replacing).await? {
        invalid!(media => "storage_full");
    }

    let uploads = format!("wish-media:{}:{}", invitation.id, request.ip_network());
    let directory = format!("invitations/{}/wishes", invitation.id);

    if kind != MediaKind::Photo {
        if rate_limit::attempt(&uploads, Limit::per_hour(30)).await?.is_err() {
            invalid!(wish => "throttled");
        }
        log_media_check(invitation, kind, &file).await;
        let path = file.store(directory).await?;
        return Ok(Some(StoredMedia { kind, path, bytes }));
    }

    // Counted once the photo has its turn, so a guest asked to try again because others were being decoded has
    // spent no upload; checked before as well, so a guest out of uploads doesn't wait for a turn first.
    if rate_limit::check(&uploads, Limit::per_hour(30)).await?.is_err() {
        invalid!(wish => "throttled");
    }
    let Some(turn) = Photo::take_turn().await? else {
        invalid!(media => "busy");
    };
    if rate_limit::attempt(&uploads, Limit::per_hour(30)).await?.is_err() {
        invalid!(wish => "throttled");
    }

    // Stored as the couple's photo is: upright, scaled down and without its metadata, the guest's location included.
    let photo = match Photo::from_upload(turn, &file).await? {
        Ok(photo) => photo,
        Err(PhotoError::TooLarge) => invalid!(media => "too_many_pixels"),
        Err(_) => invalid!(media => "unreadable"),
    };
    let stored = photo.jpeg.len() as u64;
    // The room was checked for the upload, which its JPEG nearly always undercuts; a flat PNG's can outgrow it...
    if stored > bytes && !invitation.has_room_for(allowance, stored, replacing).await? {
        invalid!(media => "storage_full");
    }
    let path = format!("{directory}/{}.jpg", str::random(40));
    storage::put(&path, photo.jpeg.as_slice()).await?;

    Ok(Some(StoredMedia {
        kind,
        path,
        bytes: stored,
    }))
}

async fn allow_another_attempt(invitation: &Invitation, request: &Request) -> laravel::Result<()> {
    let attempts = format!("wishes:{}:{}", invitation.id, request.ip_network());

    if rate_limit::attempt(&attempts, Limit::per_minute(6)).await?.is_err() {
        invalid!(wish => "throttled");
    }

    Ok(())
}
