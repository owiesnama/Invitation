use laravel::storage::{self, FileResponse};

use crate::http::CurrentInvitation;
use crate::support::share_card::ShareCard;

/// The card for the theme and details guests see.
pub async fn show(CurrentInvitation(invitation): CurrentInvitation) -> laravel::Result<FileResponse> {
    let wedding = invitation.wedding();
    let path = ShareCard::of(invitation.id, &invitation.active_theme(), &wedding)?
        .store(&wedding)
        .await?;

    storage::response(&path)
}
