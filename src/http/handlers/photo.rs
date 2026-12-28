use laravel::storage::{self, FileResponse};

use crate::http::CurrentInvitation;

pub async fn show(CurrentInvitation(invitation): CurrentInvitation) -> laravel::Result<FileResponse> {
    let Some(path) = invitation.photo.as_deref() else {
        return Err(laravel::abort(404));
    };

    storage::response(path)
}
