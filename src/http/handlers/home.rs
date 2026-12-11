use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};

use crate::models::User;

/// The platform's front page, until the marketing site replaces it. Signed in, it leads to the dashboard.
pub async fn show(auth: Auth<User>) -> laravel::Result<Page> {
    Ok(inertia::render("Home", props! { signed_in => auth.check().await? }))
}
