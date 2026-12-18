use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;

use crate::http::handlers::sessions;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

/// A new password signs the account out on every other device and ends their exemption from the sign-in limit; this
/// browser stays signed in and keeps its own.
pub async fn update(
    auth: Auth<User>,
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UpdatePassword>,
) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;
    let user = User::find(user.id).await?.unwrap_or(user);

    Ok(Redirect::back()
        .with("status", "password-updated")
        .with_cookie(sessions::known_device_cookie(&user)))
}
