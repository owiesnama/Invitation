//! Who pays for a package online, through Paddle's checkout, and who asks for one as before (`package_requests`),
//! as `CHECKOUT` says. Every page and handler that deals with paying asks `is_open_for`, so none describes a step the
//! setting has turned off.

use crate::config::services::{Checkout, Paddle};
use crate::models::User;

/// What `CHECKOUT` says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Nobody pays online: couples ask for a package and the operator activates it. No call is made to Paddle.
    Requests,
    /// Administrators only, for the owner's live test; customers ask, as under `Requests`.
    Admins,
    /// Everyone.
    Open,
}

impl Mode {
    fn named(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "requests" => Some(Self::Requests),
            "admins" => Some(Self::Admins),
            "open" => Some(Self::Open),
            _ => None,
        }
    }
}

/// What checkout is now.
pub fn mode() -> Mode {
    let config = laravel::config();

    mode_of(config.section::<Checkout>(), config.section::<Paddle>())
}

/// What `checkout` means with these Paddle settings: a value it doesn't know, or any value but `requests` while
/// Paddle isn't configured, counts as `requests`.
pub fn mode_of(checkout: &Checkout, paddle: &Paddle) -> Mode {
    match Mode::named(&checkout.mode) {
        Some(Mode::Requests) | None => Mode::Requests,
        Some(_) if !missing(paddle).is_empty() => Mode::Requests,
        Some(mode) => mode,
    }
}

/// Whether `user` pays online rather than asking for a package.
pub fn is_open_for(user: &User) -> bool {
    open_for(mode(), user)
}

pub fn open_for(mode: Mode, user: &User) -> bool {
    match mode {
        Mode::Requests => false,
        Mode::Admins => user.is_admin(),
        Mode::Open => true,
    }
}

/// The Paddle settings checkout needs that are unset or unusable, by name. The product is needed only if the
/// packages' prices are given on one, which the sandbox decides, so it isn't among them.
pub fn missing(paddle: &Paddle) -> Vec<&'static str> {
    let given = |value: &Option<String>| value.as_deref().is_some_and(|value| !value.trim().is_empty());
    let environment = paddle
        .environment
        .as_deref()
        .is_some_and(|environment| matches!(environment.trim(), "sandbox" | "live"));

    [
        ("PADDLE_ENVIRONMENT", environment),
        ("PADDLE_API_KEY", given(&paddle.api_key)),
        ("PADDLE_CLIENT_TOKEN", given(&paddle.client_token)),
        ("PADDLE_WEBHOOK_SECRET", given(&paddle.webhook_secret)),
    ]
    .into_iter()
    .filter(|(_, set)| !set)
    .map(|(name, _)| name)
    .collect()
}

/// What the startup log says about checkout: a value of `CHECKOUT` it doesn't know, and a checkout turned on without
/// the Paddle settings it needs, named but never with their values.
pub fn startup_warnings(checkout: &Checkout, paddle: &Paddle) -> Vec<String> {
    match Mode::named(&checkout.mode) {
        None => vec![
            "CHECKOUT isn't `requests`, `admins` or `open`, so it counts as `requests`: couples ask for a package."
                .to_string(),
        ],
        Some(Mode::Requests) => Vec::new(),
        Some(_) => {
            let missing = missing(paddle);
            if missing.is_empty() {
                return Vec::new();
            }

            vec![format!(
                "CHECKOUT needs Paddle, and {} {} unset or unusable, so it counts as `requests`: couples ask for a \
                 package.",
                missing.join(", "),
                if missing.len() == 1 { "is" } else { "are" }
            )]
        }
    }
}
