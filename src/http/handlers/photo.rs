use laravel::prelude::*;
use laravel::storage;

use crate::http::CurrentInvitation;
use crate::http::cache::{self, Version};

pub async fn show(
    CurrentInvitation(invitation): CurrentInvitation,
    Query(version): Query<Version>,
) -> laravel::Result<Response> {
    let (Some(path), Some(current)) = (invitation.photo.as_deref(), invitation.photo_version()) else {
        return Err(laravel::abort(404));
    };

    Ok(cache::versioned(
        storage::response(path)?,
        version.v.as_deref(),
        current,
    ))
}
