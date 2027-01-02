use laravel::auth::EmailVerification;
use laravel::db;
use laravel::hash::Password;
use laravel::model::update;
use laravel::prelude::*;

use crate::http::handlers::{email_verification, sessions};
use crate::models::User;
use crate::support::retention;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateEmail {
    #[validate(required, current_password)]
    current_password: Password,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
}

/// A new address must be confirmed before the dashboard opens again, and a retention notice sent to the old one is
/// forgotten, so it is sent again to the new one rather than counted as read. Links sent to the old one stop working, because
/// each link is tied to the address it was sent to, and so do other browsers' known-device marks; this one gets a fresh
/// mark.
pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<UpdateEmail>,
) -> laravel::Result<Redirect> {
    if form.email == user.email {
        return Ok(Redirect::back());
    }

    db::transaction(async |_tx| {
        update!(user {
            email: &form.email,
            email_verified_at: None
        })
        .await?;
        retention::forget_notices_of(user.id).await
    })
    .await?;
    email_verification::send_link(&verification, &user).await;

    Ok(Redirect::back()
        .with("status", "email-updated")
        .with_cookie(sessions::known_device_cookie(&user)))
}
