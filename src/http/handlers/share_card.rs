use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};

use crate::http::handlers::invitation::Preview;
use crate::models::User;
use crate::support::share_card::ShareCard;
use crate::support::{themes, wedding};

/// The card for the theme guests see, or, for the couple, for a theme they are looking at.
pub async fn show(auth: Auth<User>, Query(preview): Query<Preview>) -> laravel::Result<FileResponse> {
    let theme = match preview.theme.filter(|slug| themes::exists(slug)) {
        Some(previewed) if auth.check().await? => previewed,
        _ => themes::active().await?,
    };
    let wedding = wedding::current().await?;

    let path = ShareCard::of(&theme, &wedding)?.store(&wedding).await?;

    storage::response(&path)
}
