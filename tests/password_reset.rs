use app::mail::ResetYourPassword;
use app::models::{Invitation, User};
use app::testing::at;
use laravel::mail;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

/// The link in the last reset email.
fn emailed_link(mail: &mail::MailFake) -> String {
    let emails = mail.queued::<ResetYourPassword>();

    emails.last().expect("a reset email was sent").mailable().url.clone()
}

fn token_of(link: &str) -> String {
    link.split("/reset-password/")
        .nth(1)
        .and_then(|rest| rest.split('?').next())
        .expect("the link carries a token")
        .to_string()
}

async fn ask_for_a_link(app: &Application, email: &str) -> TestResponse {
    app.post("/forgot-password")
        .from("/forgot-password")
        .form([("email", email)])
        .await
}

fn new_password<'a>(token: &'a str, email: &'a str) -> [(&'a str, &'a str); 4] {
    [
        ("token", token),
        ("email", email),
        ("password", "a whole new secret"),
        ("password_confirmation", "a whole new secret"),
    ]
}

#[laravel::test]
async fn known_and_unknown_addresses_get_the_same_answer(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    for email in [user.email.as_str(), "nobody@example.com"] {
        ask_for_a_link(&app, email)
            .await
            .assert_redirect_to("/forgot-password")
            .assert_session_has("status", "reset-link-sent");
    }

    mail.assert_queued_times::<ResetYourPassword>(1);
    mail.assert_queued_where::<ResetYourPassword>(|queued| {
        queued.has_to(&user.email)
            && queued
                .mailable()
                .url
                .starts_with("http://localhost:8000/reset-password/")
    });

    Ok(())
}

#[laravel::test]
async fn the_emailed_link_sets_a_new_password_once(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    ask_for_a_link(&app, &user.email).await;
    let link = emailed_link(&mail);
    let token = token_of(&link);

    app.get(&link)
        .await
        .assert_inertia()
        .component("ResetPassword")
        .equals("token", &token)
        .equals("email", &user.email);

    app.post("/reset-password")
        .form(new_password(&token, &user.email))
        .await
        .assert_redirect_to("/login")
        .assert_session_has("status", "password-reset")
        .assert_guest();

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "a whole new secret")])
        .await
        .assert_authenticated_as(&user);

    app.get(&link).await.assert_inertia().component("ResetLinkExpired");
    app.post("/reset-password")
        .from(&link)
        .form(new_password(&token, &user.email))
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}

#[laravel::test]
async fn a_link_expires_after_an_hour(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    ask_for_a_link(&app, &user.email).await;
    let link = emailed_link(&mail);

    app.travel(61.minutes());

    app.get(&link).await.assert_inertia().component("ResetLinkExpired");
    app.post("/reset-password")
        .from(&link)
        .form(new_password(&token_of(&link), &user.email))
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}

#[laravel::test]
async fn a_link_only_resets_the_account_it_was_sent_to(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let someone_else = User::factory().create().await?;

    ask_for_a_link(&app, &user.email).await;
    let token = token_of(&emailed_link(&mail));

    app.post("/reset-password")
        .from("/forgot-password")
        .form(new_password(&token, &someone_else.email))
        .await
        .assert_redirect_back_with_errors(&["email"]);

    app.post("/login")
        .form([("email", someone_else.email.as_str()), ("password", "password")])
        .await
        .assert_authenticated_as(&someone_else);

    Ok(())
}

#[laravel::test]
async fn a_reset_signs_the_account_out_everywhere(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let elsewhere = app
        .post("/login")
        .form([
            ("email", user.email.as_str()),
            ("password", "password"),
            ("remember", "1"),
        ])
        .await;
    elsewhere.assert_authenticated_as(&user);

    ask_for_a_link(&app, &user.email).await;
    app.post("/reset-password")
        .form(new_password(&token_of(&emailed_link(&mail)), &user.email))
        .await
        .assert_redirect_to("/login");

    app.get("/dashboard")
        .with_cookies_from(&elsewhere)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn a_weak_or_unconfirmed_password_is_refused(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    ask_for_a_link(&app, &user.email).await;
    let token = token_of(&emailed_link(&mail));

    for (password, confirmation) in [("short", "short"), ("a long secret", "another secret")] {
        app.post("/reset-password")
            .from("/forgot-password")
            .form([
                ("token", token.as_str()),
                ("email", user.email.as_str()),
                ("password", password),
                ("password_confirmation", confirmation),
            ])
            .await
            .assert_redirect_back_with_errors(&["password"]);
    }

    // The link still works, so the person can try again.
    app.post("/reset-password")
        .form(new_password(&token, &user.email))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn one_address_asks_for_five_links_an_hour(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();

    for number in 1..=5 {
        app.post("/forgot-password")
            .with_ip([203, 0, 113, 7])
            .form([("email", format!("person-{number}@example.com"))])
            .await
            .assert_redirect();
    }
    app.post("/forgot-password")
        .with_ip([203, 0, 113, 7])
        .form([("email", "another@example.com")])
        .await
        .assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn one_address_tries_ten_resets_an_hour(app: Application) -> laravel::Result<()> {
    for _ in 0..10 {
        app.post("/reset-password")
            .with_ip([203, 0, 113, 7])
            .from("/forgot-password")
            .form(new_password("guess", "someone@example.com"))
            .await
            .assert_redirect_back_with_errors(&["email"]);
    }
    app.post("/reset-password")
        .with_ip([203, 0, 113, 7])
        .form(new_password("guess", "someone@example.com"))
        .await
        .assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn signed_in_accounts_are_sent_away_from_the_reset_pages(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/forgot-password")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");
    app.get("/reset-password/anything")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn the_reset_pages_are_only_on_the_platform(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;

    app.get(at(&invitation, "/forgot-password")).await.assert_not_found();
    app.get(at(&invitation, "/reset-password/anything"))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_email_speaks_arabic_first_and_english_too(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    ask_for_a_link(&app, &user.email).await;

    mail.assert_queued_where::<ResetYourPassword>(|queued| {
        let html = queued.html().unwrap_or_default();
        queued.subject().starts_with("إعادة تعيين كلمة المرور")
            && html.find("اختيار كلمة مرور جديدة") < html.find("Choose a new password")
            && html.contains(&user.name)
    });

    Ok(())
}

#[laravel::test]
async fn a_link_used_twice_at_once_resets_the_password_once(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    ask_for_a_link(&app, &user.email).await;
    let token = token_of(&emailed_link(&mail));

    let reset_to = |password: &'static str| {
        app.post("/reset-password").from("/reset-password").form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", password),
            ("password_confirmation", password),
        ])
    };
    let (first, second) = tokio::join!(reset_to("first new secret"), reset_to("second new secret"));

    let went_to = |response: &TestResponse, path: &str| {
        response
            .headers()
            .get("location")
            .is_some_and(|location| location.to_str().is_ok_and(|to| to.ends_with(path)))
    };
    let winner = match (went_to(&first, "/login"), went_to(&second, "/login")) {
        (true, false) => "first new secret",
        (false, true) => "second new secret",
        _ => panic!("exactly one of the two resets goes through"),
    };

    for password in ["first new secret", "second new secret"] {
        let signed_in = app
            .post("/login")
            .form([("email", user.email.as_str()), ("password", password)])
            .await;
        assert_eq!(went_to(&signed_in, "/dashboard"), password == winner);
    }

    Ok(())
}

#[laravel::test]
async fn the_reset_pages_keep_the_token_to_themselves(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    ask_for_a_link(&app, &user.email).await;
    let link = emailed_link(&mail);

    for page in [link.as_str(), "/reset-password/not-a-token?email=nobody%40example.com"] {
        app.get(page)
            .await
            .assert_ok()
            .assert_header("cache-control", "no-store")
            .assert_header("referrer-policy", "no-referrer");
    }

    Ok(())
}

/// Resend without a key refuses every email before reaching the network.
fn with_a_broken_mailer() -> Application {
    app::testing::configure()
        .with_envs([("MAIL_MAILER", "resend"), ("RESEND_API_KEY", "")])
        .create()
}

#[laravel::test(app = with_a_broken_mailer)]
async fn a_link_that_cannot_be_sent_gets_the_same_answer(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for email in [user.email.as_str(), "nobody@example.com"] {
        ask_for_a_link(&app, email)
            .await
            .assert_redirect_to("/forgot-password")
            .assert_session_has("status", "reset-link-sent");
    }

    Ok(())
}

#[laravel::test]
async fn a_reset_ends_every_known_device(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let known_device = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .cookie("known_device")
        .expect("signing in marks the browser");

    ask_for_a_link(&app, &user.email).await;
    app.post("/reset-password")
        .form(new_password(&token_of(&emailed_link(&mail)), &user.email))
        .await
        .assert_redirect_to("/login");

    for address in 1..=20 {
        app.post("/login")
            .with_ip([203, 0, 113, address])
            .form([("email", user.email.as_str()), ("password", "wrong")])
            .await
            .assert_redirect();
    }
    app.post("/login")
        .with_ip([198, 51, 100, 4])
        .cookie("known_device", &known_device)
        .form([("email", user.email.as_str()), ("password", "a whole new secret")])
        .await
        .assert_too_many_requests();

    Ok(())
}
