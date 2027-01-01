use app::config::services::{Checkout, Paddle};
use app::models::User;
use app::support::checkout::{self, Mode};
use laravel::testing::prelude::*;

fn paddle() -> Paddle {
    Paddle {
        environment: Some("sandbox".into()),
        api_key: Some("made-up-api-key".into()),
        client_token: Some("made-up-client-token".into()),
        webhook_secret: Some("made-up-webhook-secret".into()),
        product_id: None,
    }
}

fn checkout(mode: &str) -> Checkout {
    Checkout { mode: mode.into() }
}

fn open_without_paddle() -> Application {
    app::testing::configure().with_env("CHECKOUT", "open").create()
}

fn open_with_paddle() -> Application {
    app::testing::configure()
        .with_envs([
            ("CHECKOUT", "admins"),
            ("PADDLE_ENVIRONMENT", "sandbox"),
            ("PADDLE_API_KEY", "made-up-api-key"),
            ("PADDLE_CLIENT_TOKEN", "made-up-client-token"),
            ("PADDLE_WEBHOOK_SECRET", "made-up-webhook-secret"),
        ])
        .create()
}

#[test]
fn checkout_is_what_it_says_only_with_paddle_configured() {
    assert_eq!(checkout::mode_of(&checkout("requests"), &paddle()), Mode::Requests);
    assert_eq!(checkout::mode_of(&checkout("admins"), &paddle()), Mode::Admins);
    assert_eq!(checkout::mode_of(&checkout(" Open "), &paddle()), Mode::Open);
    assert_eq!(checkout::mode_of(&checkout("yes"), &paddle()), Mode::Requests);

    let unset = Paddle {
        api_key: Some(" ".into()),
        ..paddle()
    };
    assert_eq!(checkout::mode_of(&checkout("open"), &unset), Mode::Requests);
    let elsewhere = Paddle {
        environment: Some("production".into()),
        ..paddle()
    };
    assert_eq!(checkout::mode_of(&checkout("open"), &elsewhere), Mode::Requests);
}

#[laravel::test]
async fn admins_alone_pay_online_while_checkout_is_for_admins(_app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;

    for user in [&customer, &admin] {
        assert!(!checkout::open_for(Mode::Requests, user));
        assert!(checkout::open_for(Mode::Open, user));
    }
    assert!(!checkout::open_for(Mode::Admins, &customer));
    assert!(checkout::open_for(Mode::Admins, &admin));

    Ok(())
}

/// The default is asking, as before checkout, and a test app holds no Paddle key, whatever the developer's `.env`
/// says: `app::testing` pins them.
#[laravel::test]
async fn nobody_pays_online_by_default(_app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let config = laravel::config();
    let paddle = config.section::<Paddle>();
    for value in [
        &paddle.environment,
        &paddle.api_key,
        &paddle.client_token,
        &paddle.webhook_secret,
        &paddle.product_id,
    ] {
        assert!(
            value.as_deref().is_none_or(str::is_empty),
            "a test app holds no Paddle setting"
        );
    }
    assert_eq!(config.section::<Checkout>().mode, "requests");

    assert_eq!(checkout::mode(), Mode::Requests);
    assert!(!checkout::is_open_for(&admin));

    Ok(())
}

#[laravel::test(app = open_without_paddle)]
async fn checkout_without_paddle_counts_as_requests(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    assert_eq!(checkout::mode(), Mode::Requests);
    assert!(!checkout::is_open_for(&user));

    Ok(())
}

#[laravel::test(app = open_with_paddle)]
async fn the_settings_are_read_from_the_environment(_app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    assert_eq!(checkout::mode(), Mode::Admins);
    assert!(checkout::is_open_for(&admin));

    Ok(())
}

#[test]
fn startup_names_what_checkout_is_missing_and_never_a_value() {
    assert!(checkout::startup_warnings(&checkout("requests"), &paddle()).is_empty());
    assert!(checkout::startup_warnings(&checkout("open"), &paddle()).is_empty());
    let nothing = Paddle {
        environment: None,
        api_key: None,
        client_token: None,
        webhook_secret: None,
        product_id: None,
    };
    assert!(
        checkout::startup_warnings(&checkout("requests"), &nothing).is_empty(),
        "asking needs no Paddle"
    );

    let warnings = checkout::startup_warnings(&checkout("admins"), &nothing);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains(
        "PADDLE_ENVIRONMENT, PADDLE_API_KEY, PADDLE_CLIENT_TOKEN, PADDLE_WEBHOOK_SECRET are unset or unusable"
    ));
    assert!(warnings[0].contains("counts as `requests`"));

    let without_secret = Paddle {
        webhook_secret: Some(String::new()),
        ..paddle()
    };
    let warnings = checkout::startup_warnings(&checkout("open"), &without_secret);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains("PADDLE_WEBHOOK_SECRET is unset or unusable"));
    assert!(!warnings[0].contains("made-up"), "no value is logged");

    let warnings = checkout::startup_warnings(&checkout("everyone"), &paddle());
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].starts_with("CHECKOUT isn't `requests`, `admins` or `open`"));
}
