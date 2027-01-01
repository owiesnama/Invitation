use laravel::auth::Auth;
use laravel::cookie::Cookie;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;
use sha2::{Digest, Sha256};

use crate::config::services::Registration;
use crate::http::Lang;
use crate::http::handlers::dashboard::invitations;
use crate::http::handlers::marketing;
use crate::models::User;

/// The account this browser last signed in to, with a fingerprint of that account's password. Encrypted and signed like
/// every cookie of the `web` group, so it can't be read or forged; renewed at each sign-in, so a browser unused for a
/// season loses its exemption; and any new password, from a reset or a change, ends it everywhere.
const KNOWN_DEVICE: &str = "known_device";
const KNOWN_DEVICE_DAYS: i64 = 90;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    let registration_open = laravel::config().section::<Registration>().open;

    inertia::render("Login", props! { registration_open })
}

pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let from_this_address = (
        format!("login:{}|{}", login.email, login.request().ip_network()),
        Limit::per_minute(5),
    );
    // Wrong passwords from any number of addresses slow down together, except on a device that signed in to the
    // account before: whoever guesses can delay new devices, but can't lock the owner out of their own.
    let from_anywhere = (format!("login:{}", login.email), Limit::per_hour(20));
    let account = User::query().filter(User::email.eq(&login.email)).first().await?;
    let known_device = account
        .as_ref()
        .is_some_and(|account| login.request().cookie(KNOWN_DEVICE) == Some(known_device_mark(account)));

    rate_limit::check(&from_this_address.0, from_this_address.1).await??;
    if !known_device {
        rate_limit::check(&from_anywhere.0, from_anywhere.1).await??;
    }

    let user = match auth
        .attempt(&login.email, &login.password)
        .remember(login.remember)
        .await
    {
        Ok(user) => user,
        Err(error) => {
            for (key, limit) in [&from_this_address, &from_anywhere] {
                rate_limit::hit(key, *limit).await?;
            }

            return Err(error);
        }
    };

    rate_limit::clear(&from_this_address.0).await?;
    rate_limit::clear(&from_anywhere.0).await?;

    // Signing in may have rehashed the password, so the mark is taken from the account as it is stored now.
    let user = User::find(user.id).await?.unwrap_or(user);

    Ok(Redirect::intended(invitations::index, ()).with_cookie(known_device_cookie(&user)))
}

/// The cookie that exempts this browser from the account-wide limit on wrong passwords.
pub fn known_device_cookie(user: &User) -> Cookie {
    Cookie::new(KNOWN_DEVICE, known_device_mark(user)).max_age(KNOWN_DEVICE_DAYS.days())
}

/// Ties the mark to the account's id, password and email, so a new password or a new address ends older marks.
fn known_device_mark(user: &User) -> String {
    let fingerprint = Sha256::digest(format!("{}\n{}", user.password.as_str(), user.email));

    format!("{}:{}", user.id, hex::encode(&fingerprint[..8]))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to(marketing::landing(Lang::Ar, "")))
}
