use laravel::auth::Auth;
use laravel::cookie::Cookie;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;

use crate::config::services::Registration;
use crate::http::handlers::dashboard::invitations;
use crate::http::handlers::home;
use crate::models::User;

/// The account this browser last signed in to. Encrypted and signed like every cookie of the `web` group, so it can't
/// be read or forged, and renewed at each sign-in, so a browser unused for a season loses its exemption.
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
        format!("login:{}|{}", login.email, login.request().ip()),
        Limit::per_minute(5),
    );
    // Wrong passwords from any number of addresses slow down together, except on a device that signed in to the
    // account before: whoever guesses can delay new devices, but can't lock the owner out of their own.
    let from_anywhere = (format!("login:{}", login.email), Limit::per_hour(20));
    let known_device = login.request().cookie(KNOWN_DEVICE).as_deref() == Some(login.email.as_str());

    rate_limit::check(&from_this_address.0, from_this_address.1).await??;
    if !known_device {
        rate_limit::check(&from_anywhere.0, from_anywhere.1).await??;
    }

    if let Err(error) = auth
        .attempt(&login.email, &login.password)
        .remember(login.remember)
        .await
    {
        for (key, limit) in [&from_this_address, &from_anywhere] {
            rate_limit::hit(key, *limit).await?;
        }

        return Err(error);
    }

    rate_limit::clear(&from_this_address.0).await?;
    rate_limit::clear(&from_anywhere.0).await?;

    Ok(Redirect::intended(invitations::index, ())
        .with_cookie(Cookie::new(KNOWN_DEVICE, login.email.clone()).max_age(KNOWN_DEVICE_DAYS.days())))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(redirect!(home::show))
}
