use laravel::auth::Passwords;
use laravel::inertia::{self, Page};
use laravel::mail;
use laravel::prelude::*;

use crate::http::handlers::password_resets;
use crate::mail::ResetYourPassword;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}

pub async fn create() -> Page {
    inertia::render("ForgotPassword", ())
}

/// Emails a reset link if the address has an account. The answer is the same either way, so the form can't be used to
/// find out who has one.
pub async fn store(passwords: Passwords<User>, Valid(form): Valid<ForgotPassword>) -> laravel::Result<Redirect> {
    passwords
        .send_reset_link_with(&form.email, async |user, token| {
            let url = route!(password_resets::create, token = &token, email = &form.email)?;

            mail::to(&user)
                .queue(ResetYourPassword {
                    name: user.name.clone(),
                    url,
                })
                .await
        })
        .await?;

    Ok(Redirect::back().with("status", "reset-link-sent"))
}
