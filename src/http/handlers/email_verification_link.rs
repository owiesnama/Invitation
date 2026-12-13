use laravel::auth::{EmailVerification, InvalidVerificationLink};
use laravel::prelude::*;
use laravel::url::InvalidSignature;

use crate::http::handlers::dashboard::invitations;
use crate::http::handlers::email_verification;
use crate::models::User;

/// Opening the emailed link confirms the address. A link that expired, was altered, or was sent to another account
/// or an old address leads back to the notice, which offers a new one.
#[laravel::auth::page(verify_email)]
pub async fn show(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    if let Err(error) = verification.verify().await {
        if error.is::<InvalidSignature>() || error.is::<InvalidVerificationLink>() {
            return Ok(redirect!(email_verification::show).with("status", "verification-invalid"));
        }

        return Err(error);
    }

    Ok(Redirect::intended(invitations::index, ()))
}
