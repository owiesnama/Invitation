use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::sessions;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

/// The token is in this page's address, so neither a cache nor the sites the page loads fonts from may keep it.
const KEEP_THE_TOKEN_IN: [(&str, &str); 2] = [("cache-control", "no-store"), ("referrer-policy", "no-referrer")];

/// The emailed link's form. A link that expired or was used already says so, rather than offering a form that would
/// fail.
#[laravel::auth::page(reset_password)]
pub async fn create(
    passwords: Passwords<User>,
    Params(token): Params<String>,
    Query(ResetLink { email }): Query<ResetLink>,
) -> laravel::Result<Page> {
    let page = match passwords.validate(&email, &token).await? {
        Some(_) => inertia::render("ResetPassword", props! { token, email }),
        None => inertia::render("ResetLinkExpired", ()),
    };

    Ok(page.with_headers(KEEP_THE_TOKEN_IN))
}

/// Sets the new password, which signs the account out everywhere, and sends the person to sign in with it.
pub async fn store(passwords: Passwords<User>, Valid(form): Valid<ResetPassword>) -> laravel::Result<Redirect> {
    passwords.reset(&form.email, &form.token, &form.password).await?;

    Ok(redirect!(sessions::create).with("status", "password-reset"))
}
