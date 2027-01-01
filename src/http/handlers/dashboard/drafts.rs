use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::dashboard;
use crate::models::{Invitation, User};
use crate::support::wedding::WeddingDraft;

/// Keeps what the owner has typed, saved by the builder as they go, and answers with what is still missing.
pub async fn update(
    mut invitation: Invitation,
    Valid(draft): Valid<WeddingDraft>,
) -> laravel::Result<Json<serde_json::Value>> {
    invitation.save_draft(&draft).await?;

    Ok(Json(json!({ "missing": draft.missing(invitation.occasion) })))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut invitation: Invitation,
) -> laravel::Result<Redirect> {
    dashboard::authorize(&user, &invitation).await?;

    invitation.discard_draft().await?;

    Ok(Redirect::back())
}
