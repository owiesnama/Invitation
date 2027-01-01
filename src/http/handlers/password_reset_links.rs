use laravel::auth::Passwords;
use laravel::inertia::{self, Page};
use laravel::mail;
use laravel::prelude::*;

use crate::http::handlers::password_resets;
use crate::mail::{ResetYourPassword, support_reply_to};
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
///
/// A link that can't be sent is logged rather than shown, since an error would only ever appear for addresses that
/// have an account.
pub async fn store(passwords: Passwords<User>, Valid(form): Valid<ForgotPassword>) -> Redirect {
    let sent = passwords
        .send_reset_link_with(&form.email, async |user, token| {
            let url = route!(password_resets::create, token = &token, email = &form.email)?;

            mail::to(&user)
                .queue(ResetYourPassword {
                    name: user.name.clone(),
                    url,
                    reply_to: support_reply_to(),
                })
                .await
        })
        .await;
    if let Err(error) = sent {
        tracing::error!("A password reset link could not be sent ({error}).");
    }

    Redirect::back().with("status", "reset-link-sent")
}
