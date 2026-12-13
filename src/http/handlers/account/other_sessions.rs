use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;

use crate::http::handlers::sessions;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct SignOutOtherSessions {
    #[validate(required, current_password)]
    password: Password,
}

/// Rehashes the same password, which signs every other device out and ends their exemption from the sign-in limit.
pub async fn destroy(
    auth: Auth<User>,
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<SignOutOtherSessions>,
) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;
    let user = User::find(user.id).await?.unwrap_or(user);

    Ok(Redirect::back()
        .with("status", "other-sessions-ended")
        .with_cookie(sessions::known_device_cookie(&user)))
}
