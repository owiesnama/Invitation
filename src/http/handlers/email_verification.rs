use laravel::auth::{EmailVerification, MustVerifyEmail};
use laravel::inertia::{self, props};
use laravel::mail;
use laravel::prelude::*;

use crate::http::handlers::dashboard::invitations;
use crate::mail::{VerifyYourEmail, support_reply_to};
use crate::models::User;

/// Asks a new account to open the link in their email, and to ask for another.
#[laravel::auth::page(verification_notice)]
pub async fn show(Authenticated(user): Authenticated<User>) -> Response {
    if user.has_verified_email() {
        return Redirect::intended(invitations::index, ()).into_response();
    }

    inertia::render("VerifyEmail", props! { email => &user.email }).into_response()
}

/// Sends another link.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    verification: EmailVerification<User>,
) -> laravel::Result<Redirect> {
    if user.has_verified_email() {
        return Ok(Redirect::intended(invitations::index, ()));
    }

    send_link(&verification, &user).await;

    Ok(Redirect::back().with("status", "verification-sent"))
}

/// Emails the account a link that confirms its address.
///
/// A link that can't be sent, as when the mail queue is `sync` and the provider refuses it, is logged rather than
/// shown: the account or its new address is already saved, and the verification page offers another link.
pub async fn send_link(verification: &EmailVerification<User>, user: &User) {
    let sent = async {
        let url = verification.url(user)?;

        mail::to(user)
            .queue(VerifyYourEmail {
                name: user.name.clone(),
                url,
                reply_to: support_reply_to(),
            })
            .await
    }
    .await;
    if let Err(error) = sent {
        tracing::error!("An email verification link could not be sent ({error}).");
    }
}
