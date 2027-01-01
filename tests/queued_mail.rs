use app::config::services::CloudflareEmail;
use app::mail::{ResetYourPassword, VerifyYourEmail};
use app::models::User;
use app::support::cloudflare_email;
use laravel::config::mail::Mail;
use laravel::config::queue::Queue;
use laravel::db;
use laravel::http::client::{self, HttpFake};
use laravel::mail;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

/// As above, with two tries ten seconds apart.
fn queued_with_two_tries() -> Application {
    app::testing::configure()
        .with_envs([
            ("QUEUE_CONNECTION", "database"),
            ("MAIL_MAILER", "cloudflare"),
            ("CLOUDFLARE_EMAIL_ACCOUNT_ID", "made-up-account"),
            ("CLOUDFLARE_EMAIL_API_TOKEN", "made-up-api-token"),
            ("MAIL_TRIES", "2"),
            ("MAIL_BACKOFF", "10"),
        ])
        .create()
}

/// Production's setting: email waits on the database queue for a worker, which sends it through Cloudflare with a
/// made-up account; tests fake its API.
fn queued_through_cloudflare() -> Application {
    app::testing::configure()
        .with_envs([
            ("QUEUE_CONNECTION", "database"),
            ("MAIL_MAILER", "cloudflare"),
            ("CLOUDFLARE_EMAIL_ACCOUNT_ID", "made-up-account"),
            ("CLOUDFLARE_EMAIL_API_TOKEN", "made-up-api-token"),
            ("MAIL_FROM_ADDRESS", "no-reply@example.com"),
        ])
        .create()
}

fn cloudflare(answer: impl Into<client::FakeHandler>) -> HttpFake {
    client::fake()
        .with("api.cloudflare.com/client/v4/accounts/*/email/sending/send", answer)
        .prevent_stray_requests()
}

fn accepted() -> serde_json::Value {
    json!({
        "success": true,
        "errors": [],
        "messages": [],
        "result": { "message_id": "<made-up-id@example.com>", "delivered": ["guest@example.com"] },
    })
}

fn refused(status: u16, code: u64, message: &str) -> client::FakeResponse {
    client::response().status(status).json(json!({
        "success": false,
        "errors": [{ "code": code, "message": message }],
        "messages": [],
        "result": null,
    }))
}

/// The emails waiting for the worker, and those it gave up on.
async fn waiting_and_failed() -> laravel::Result<(i64, i64)> {
    let waiting = db::query!("SELECT COUNT(*) FROM jobs").scalar::<i64>().await?;
    let failed = db::query!("SELECT COUNT(*) FROM failed_jobs").scalar::<i64>().await?;

    Ok((waiting.unwrap_or(0), failed.unwrap_or(0)))
}

async fn ask_for_a_reset_link(app: &Application, user: &User) {
    app.post("/forgot-password")
        .from("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect_to("/forgot-password")
        .assert_session_has("status", "reset-link-sent");
}

#[laravel::test(app = queued_through_cloudflare)]
async fn the_database_queue_does_not_warn_at_startup(_app: Application) -> laravel::Result<()> {
    let config = laravel::config();

    let warnings = cloudflare_email::startup_warnings(
        config.section::<Mail>(),
        config.section::<Queue>(),
        config.section::<CloudflareEmail>(),
    );

    assert!(warnings.is_empty(), "{warnings:?}");

    Ok(())
}

async fn work(app: &Application) {
    app.command("queue:work database --stop-when-empty")
        .await
        .assert_successful();
}

#[laravel::test(app = queued_through_cloudflare)]
async fn the_reset_and_verification_links_go_onto_the_database_queue(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    ask_for_a_reset_link(&app, &user).await;
    app.post("/register")
        .form([
            ("name", "Israa"),
            ("email", "israa@example.com"),
            ("password", "a long secret"),
            ("password_confirmation", "a long secret"),
        ])
        .await
        .assert_redirect_to("/verify-email");

    mail.assert_queued_where::<ResetYourPassword>(|queued| {
        queued.has_to(&user.email) && queued.connection() == "database"
    });
    mail.assert_queued_where::<VerifyYourEmail>(|queued| {
        queued.has_to("israa@example.com") && queued.connection() == "database"
    });
    mail.assert_sent_times::<ResetYourPassword>(0);

    Ok(())
}

#[laravel::test(app = queued_through_cloudflare)]
async fn the_answer_does_not_wait_for_cloudflare_and_the_worker_sends_the_link(
    app: Application,
) -> laravel::Result<()> {
    let http = cloudflare(accepted());
    let user = User::factory().create().await?;

    ask_for_a_reset_link(&app, &user).await;

    http.assert_nothing_sent();
    assert_eq!(waiting_and_failed().await?, (1, 0));

    work(&app).await;

    http.assert_sent_count(1);
    http.assert_sent(|request| {
        let body = request.data();
        body["to"] == json!([{ "address": user.email, "name": user.name }])
            && body["subject"] == "إعادة تعيين كلمة المرور · Reset your password"
            && body["text"]
                .as_str()
                .is_some_and(|text| text.contains("/reset-password/"))
    });
    assert_eq!(waiting_and_failed().await?, (0, 0));

    Ok(())
}

#[laravel::test(app = queued_through_cloudflare)]
async fn a_new_accounts_confirmation_link_is_sent_by_the_worker(app: Application) -> laravel::Result<()> {
    let http = cloudflare(accepted());

    app.post("/register")
        .form([
            ("name", "Israa"),
            ("email", "israa@example.com"),
            ("password", "a long secret"),
            ("password_confirmation", "a long secret"),
        ])
        .await
        .assert_redirect_to("/verify-email");
    http.assert_nothing_sent();

    work(&app).await;

    http.assert_sent_count(1);
    http.assert_sent(|request| {
        let body = request.data();
        body["to"][0]["address"] == "israa@example.com"
            && body["subject"] == "تأكيد بريدك الإلكتروني · Confirm your email address"
    });

    Ok(())
}

#[laravel::test(app = queued_through_cloudflare)]
async fn an_outage_keeps_the_email_waiting_for_another_try(app: Application) -> laravel::Result<()> {
    let http = cloudflare(refused(503, 10100, "email.sending.error.authentication.upstream"));
    let user = User::factory().create().await?;

    ask_for_a_reset_link(&app, &user).await;
    work(&app).await;

    http.assert_sent_count(1);
    let attempts = db::query!("SELECT attempts FROM jobs").scalar::<i64>().await?;
    assert_eq!(attempts, Some(1), "the email waits in the queue, tried once");
    assert_eq!(waiting_and_failed().await?, (1, 0));

    Ok(())
}

#[laravel::test(app = queued_through_cloudflare)]
async fn a_refusal_fails_the_email_at_once_for_a_person_to_look_at(app: Application) -> laravel::Result<()> {
    let http = cloudflare(refused(403, 10204, "email.sending.error.email.sender_not_configured"));
    let user = User::factory().create().await?;

    ask_for_a_reset_link(&app, &user).await;
    work(&app).await;

    http.assert_sent_count(1);
    assert_eq!(waiting_and_failed().await?, (0, 1));

    Ok(())
}

#[laravel::test(app = queued_with_two_tries)]
async fn an_outage_past_the_last_try_fails_the_email(app: Application) -> laravel::Result<()> {
    let http = cloudflare(refused(503, 10100, "email.sending.error.authentication.upstream"));
    let user = User::factory().create().await?;

    ask_for_a_reset_link(&app, &user).await;
    work(&app).await;
    assert_eq!(waiting_and_failed().await?, (1, 0));

    app.travel(11.seconds());
    work(&app).await;

    http.assert_sent_count(2);
    assert_eq!(waiting_and_failed().await?, (0, 1));

    Ok(())
}
