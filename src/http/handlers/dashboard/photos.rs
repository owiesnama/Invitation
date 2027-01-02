use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::prelude::*;
use laravel::storage;
use laravel::validation::invalid;

use crate::http::cache::{self, Version};
use crate::http::handlers::dashboard;
use crate::models::{Invitation, InvitationPolicy, User};
use crate::support::photos::{Photo, PhotoError};

/// The framework's `image` rule would let GIF and BMP through, which the photo is never stored as.
#[laravel::input]
#[validate(authorize(InvitationPolicy::update, route("invitation")))]
pub struct PhotoUpload {
    #[validate(required, mimes("jpg", "png", "webp"), max_kilobytes(10240))]
    pub photo: UploadedFile,
}

/// The photo as the builder's preview shows it, from the dashboard's host.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    invitation: Invitation,
    Query(version): Query<Version>,
) -> laravel::Result<Response> {
    dashboard::authorize(&user, &invitation).await?;

    // The version tells the photo guests see from the one that waits to replace it.
    let revised = invitation.revised();
    let shown = if version.v.is_some() && version.v.as_deref() == invitation.photo_version() {
        &invitation
    } else {
        &revised
    };
    let Some(path) = shown.photo.as_deref() else {
        return Err(laravel::abort(404));
    };

    Ok(storage::response(path)?.with_header("cache-control", cache::NO_STORE))
}

pub async fn store(mut invitation: Invitation, Valid(upload): Valid<PhotoUpload>) -> laravel::Result<Redirect> {
    let Some(turn) = Photo::take_turn().await? else {
        invalid!(photo => "busy");
    };
    let photo = match Photo::from_upload(turn, &upload.photo).await? {
        Ok(photo) => photo,
        Err(PhotoError::TooLarge) => invalid!(photo => "too_many_pixels"),
        Err(_) => invalid!(photo => "unreadable"),
    };

    // Replacing a photo counts the new one less the old; removing one is always accepted.
    let replacing = invitation.photo_bytes_replaced();
    let allowance = invitation.allowance().await?;
    if !invitation
        .has_room_for(&allowance, photo.jpeg.len() as u64, replacing)
        .await?
    {
        invalid!(photo => "storage_full");
    }

    invitation.replace_photo(&photo).await?;
    inertia::flash("photo", "saved")?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut invitation: Invitation,
) -> laravel::Result<Redirect> {
    dashboard::authorize(&user, &invitation).await?;

    invitation.remove_photo().await?;
    inertia::flash("photo", "removed")?;

    Ok(Redirect::back())
}
