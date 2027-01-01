use app::config::services::CloudflareEmail;
use app::models::User;
use app::support::cloudflare_email::{self, CloudflareTransport};
use laravel::config::mail::{Mail, MailerConfig};
use laravel::config::queue::Queue;
use laravel::http::Method;
use laravel::http::client::{self, HttpFake, Request};
use laravel::mail::{self, Address, Attachment, Email, Message, Transport};
use laravel::queue::Refused;
use laravel::testing::prelude::*;

const ACCOUNT: &str = "made-up-account";
const TOKEN: &str = "made-up-api-token";
const ENDPOINT: &str = "https://api.cloudflare.com/client/v4/accounts/made-up-account/email/sending/send";

fn settings() -> CloudflareEmail {
    CloudflareEmail {
        account_id: Some(ACCOUNT.into()),
        api_token: Some(TOKEN.into()),
    }
}

fn transport() -> CloudflareTransport {
    CloudflareTransport::new(&settings()).expect("the made-up settings are complete")
}

/// Sending through Cloudflare with the made-up account; tests fake its API.
fn through_cloudflare() -> Application {
    app::testing::configure()
        .with_envs([
            ("MAIL_MAILER", "cloudflare"),
            ("CLOUDFLARE_EMAIL_ACCOUNT_ID", ACCOUNT),
            ("CLOUDFLARE_EMAIL_API_TOKEN", TOKEN),
            ("SUPPORT_EMAIL", "help@example.com"),
        ])
        .create()
}

fn through_cloudflare_unconfigured() -> Application {
    app::testing::configure().with_env("MAIL_MAILER", "cloudflare").create()
}

/// Cloudflare answers only at the account's send endpoint; anything else fails the test.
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
        "result": {
            "message_id": "<made-up-id@example.com>",
            "delivered": ["guest@example.com"],
            "permanent_bounces": [],
            "queued": [],
            "suppressed_recipients": [],
        },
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

/// Posted as JSON with the token as a bearer token. Compared without printing it.
fn authorised(request: &Request) -> bool {
    request.method() == Method::POST
        && request.url() == ENDPOINT
        && request.header("authorization") == Some(&format!("Bearer {TOKEN}"))
        && request.has_header("accept", "application/json")
        && request
            .header("content-type")
            .is_some_and(|value| value.starts_with("application/json"))
}

fn message() -> Message {
    Message::new()
        .to(("guest@example.com", "ضيف"))
        .subject("A test")
        .text("Hello")
}

#[test]
fn both_settings_are_required_and_named() {
    let nothing = CloudflareEmail {
        account_id: None,
        api_token: Some(" ".into()),
    };

    let error = CloudflareTransport::new(&nothing).unwrap_err();

    assert_eq!(
        error.to_string(),
        "the Cloudflare mailer isn't configured: CLOUDFLARE_EMAIL_ACCOUNT_ID, CLOUDFLARE_EMAIL_API_TOKEN unset"
    );
    assert!(cloudflare_email::missing(&settings()).is_empty());
}

#[test]
fn the_token_is_never_in_debug_output() {
    let shown = format!("{:?}", transport());

    assert!(!shown.contains(TOKEN));
    assert!(shown.contains("[hidden]"));
}

#[test]
fn startup_warns_only_when_cloudflare_is_chosen_without_what_it_needs() {
    let mut mail = Mail::default();
    mail.add_mailer("cloudflare", MailerConfig::custom("cloudflare"));
    let queue = Queue::default();
    let nothing = CloudflareEmail {
        account_id: None,
        api_token: None,
    };

    assert!(
        cloudflare_email::startup_warnings(&mail, &queue, &nothing).is_empty(),
        "the default is `log`"
    );

    mail.default = "cloudflare".into();
    let warnings = cloudflare_email::startup_warnings(&mail, &queue, &nothing);
    assert_eq!(
        warnings,
        [
            "MAIL_MAILER is `cloudflare`, and CLOUDFLARE_EMAIL_ACCOUNT_ID, CLOUDFLARE_EMAIL_API_TOKEN are unset, so no \
             email can be sent.",
            "MAIL_FROM_ADDRESS is unset, so email is sent from hello@example.com, which Cloudflare refuses: set it to \
             an address at the sending domain.",
        ]
    );

    mail.from = Address::new("no-reply@example.com").with_name("Marhab");
    assert!(cloudflare_email::startup_warnings(&mail, &queue, &settings()).is_empty());

    let without_token = CloudflareEmail {
        api_token: Some(String::new()),
        ..settings()
    };
    let warnings = cloudflare_email::startup_warnings(&mail, &queue, &without_token);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains("CLOUDFLARE_EMAIL_API_TOKEN is unset"));
    assert!(!warnings[0].contains("made-up"), "no value is logged");
}

#[test]
fn startup_warns_that_a_sync_mail_queue_sends_while_the_request_waits() {
    let mut mail = Mail::default();
    mail.add_mailer("cloudflare", MailerConfig::custom("cloudflare"));
    mail.default = "cloudflare".into();
    mail.from = Address::new("no-reply@example.com");
    let mut queue = Queue {
        default: "sync".into(),
        ..Queue::default()
    };

    let warnings = cloudflare_email::startup_warnings(&mail, &queue, &settings());
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].starts_with("Mail is sent on the `sync` queue connection `sync`"));
    assert!(warnings[0].contains("only logged, never tried again"));

    mail.queue_connection = Some("database".into());
    assert!(cloudflare_email::startup_warnings(&mail, &queue, &settings()).is_empty());

    queue.default = "database".into();
    mail.queue_connection = Some("sync".into());
    assert_eq!(cloudflare_email::startup_warnings(&mail, &queue, &settings()).len(), 1);
}

#[laravel::test]
async fn every_address_and_part_of_the_email_is_sent(_app: Application) -> laravel::Result<()> {
    let http = cloudflare(accepted());
    let email = mail::render(
        Message::new()
            .from(("hello@example.com", "مرحب"))
            .to(["guest@example.com", "other@example.com"])
            .cc(("family@example.com", "Family"))
            .bcc("archive@example.com")
            .reply_to("support@example.com")
            .subject("تهنئة · A wish")
            .html("<p>Hello</p>")
            .text("Hello")
            .header("X-Case-ID", "12345"),
    )?;

    let sent = transport().send(&email).await?;

    assert_eq!(sent.id(), Some("<made-up-id@example.com>"));
    http.assert_sent_count(1);
    http.assert_sent(|request| {
        authorised(request)
            && request.data()
                == json!({
                    "from": { "address": "hello@example.com", "name": "مرحب" },
                    "to": [{ "address": "guest@example.com" }, { "address": "other@example.com" }],
                    "cc": [{ "address": "family@example.com", "name": "Family" }],
                    "bcc": [{ "address": "archive@example.com" }],
                    "reply_to": { "address": "support@example.com" },
                    "subject": "تهنئة · A wish",
                    "html": "<p>Hello</p>",
                    "text": "Hello",
                    "headers": { "X-Case-ID": "12345" },
                })
    });

    Ok(())
}

#[laravel::test(app = through_cloudflare)]
async fn a_password_reset_goes_through_cloudflare(app: Application) -> laravel::Result<()> {
    let http = cloudflare(accepted());
    let user = User::factory().create().await?;
    let from = laravel::config().section::<Mail>().from.clone();

    app.post("/forgot-password")
        .from("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect_to("/forgot-password")
        .assert_session_has("status", "reset-link-sent");

    http.assert_sent_count(1);
    http.assert_sent(|request| {
        let body = request.data();
        let has_link = |part: &str| {
            body[part]
                .as_str()
                .is_some_and(|part| part.contains("/reset-password/"))
        };

        authorised(request)
            && body["from"] == json!({ "address": from.email(), "name": from.name() })
            && body["to"] == json!([{ "address": user.email, "name": user.name }])
            && body["subject"] == "إعادة تعيين كلمة المرور · Reset your password"
            && has_link("html")
            && has_link("text")
            && body.get("cc").is_none()
            && body["reply_to"] == json!({ "address": "help@example.com" })
    });

    Ok(())
}

#[laravel::test(app = through_cloudflare_unconfigured)]
async fn without_its_settings_nothing_is_sent_and_the_answer_is_the_same(app: Application) -> laravel::Result<()> {
    let http = cloudflare(accepted());
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .from("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect_to("/forgot-password")
        .assert_session_has("status", "reset-link-sent");

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn a_refusal_names_the_status_and_cloudflares_code_and_is_not_retried(_app: Application) -> laravel::Result<()> {
    let email = mail::render(message())?;

    for (status, code, message) in [
        (400, 10001, "email.sending.error.invalid_request_schema"),
        (401, 10101, "email.sending.error.authentication.unauthorized"),
        (403, 10204, "email.sending.error.email.sender_not_configured"),
    ] {
        let _http = cloudflare(refused(status, code, message));

        let error = transport().send(&email).await.unwrap_err();

        assert!(error.is::<Refused>(), "HTTP {status} is final");
        assert_eq!(
            error.to_string(),
            format!("Cloudflare refused the email with HTTP {status}: {code} {message}")
        );
        assert!(!format!("{error} {error:?}").contains(TOKEN));
    }

    Ok(())
}

#[laravel::test]
async fn the_daily_limit_a_setup_in_progress_and_an_outage_are_tried_again(_app: Application) -> laravel::Result<()> {
    let email = mail::render(message())?;

    for (status, code, message) in [
        (409, 10206, "email.sending.error.email.sending_not_ready"),
        (429, 10004, "email.sending.error.throttled"),
        (500, 10002, "email.sending.error.internal_server"),
        (503, 10100, "email.sending.error.authentication.upstream"),
    ] {
        let _http = cloudflare(refused(status, code, message));

        let error = transport().send(&email).await.unwrap_err();

        assert!(!error.is::<Refused>(), "HTTP {status} is tried again");
        assert_eq!(
            error.to_string(),
            format!("Cloudflare refused the email with HTTP {status}: {code} {message}")
        );
    }

    let _http = cloudflare(
        client::response()
            .status(502)
            .body("<html>Bad gateway for guest@example.com</html>"),
    );
    let error = transport().send(&email).await.unwrap_err();
    assert_eq!(error.to_string(), "Cloudflare refused the email with HTTP 502");

    Ok(())
}

#[laravel::test]
async fn an_unreachable_api_names_neither_the_account_nor_the_token(_app: Application) -> laravel::Result<()> {
    let _http = cloudflare(client::failed_connection());
    let email = mail::render(message())?;

    let error = transport().send(&email).await.unwrap_err();

    assert!(!error.is::<Refused>());
    let shown = format!("{error} {error:?}");
    assert!(!shown.contains(TOKEN));
    assert!(!shown.contains(ACCOUNT), "{shown}");

    Ok(())
}

#[laravel::test]
async fn an_email_no_recipient_will_receive_is_refused(_app: Application) -> laravel::Result<()> {
    let _http = cloudflare(json!({
        "success": true,
        "errors": [],
        "messages": [],
        "result": {
            "message_id": "<made-up-id@example.com>",
            "delivered": [],
            "permanent_bounces": ["guest@example.com"],
            "queued": [],
            "suppressed_recipients": [],
        },
    }));
    let email = mail::render(message())?;

    let error = transport().send(&email).await.unwrap_err();

    assert!(error.is::<Refused>());
    assert_eq!(
        error.to_string(),
        "Cloudflare delivered the email to no recipient: 1 bounced permanently and 0 are suppressed"
    );

    Ok(())
}

#[laravel::test]
async fn what_cloudflare_cannot_take_is_refused_before_sending(_app: Application) -> laravel::Result<()> {
    let http = cloudflare(accepted());
    let many: Vec<String> = (0..51).map(|n| format!("guest{n}@example.com")).collect();
    let emails: [(Email, &str); 3] = [
        (
            mail::render(message().bcc(many))?,
            "Cloudflare takes at most 50 recipients, and the email has 52",
        ),
        (
            mail::render(message().attach(Attachment::from_bytes("a list", "list.txt")))?,
            "the Cloudflare mailer sends no attachments",
        ),
        (
            mail::render(message().reply_to(["one@example.com", "two@example.com"]))?,
            "Cloudflare takes one reply-to address",
        ),
    ];

    for (email, reason) in emails {
        let error = transport().send(&email).await.unwrap_err();

        assert!(error.is::<Refused>());
        assert_eq!(error.to_string(), reason);
    }
    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test(app = through_cloudflare)]
async fn a_link_that_cannot_be_sent_still_saves_the_account_and_its_new_address(
    app: Application,
) -> laravel::Result<()> {
    // The test queue is `sync`, so an outage at Cloudflare, which a worker would try again, reaches the request that
    // sends the link.
    let http = cloudflare(refused(500, 10002, "email.sending.error.internal_server"));

    app.post("/register")
        .form([
            ("name", "Israa"),
            ("email", "israa@example.com"),
            ("password", "a long secret"),
            ("password_confirmation", "a long secret"),
        ])
        .await
        .assert_redirect_to("/verify-email");
    let user = User::query()
        .filter(User::email.eq("israa@example.com"))
        .first()
        .await?
        .expect("the account was created");

    app.post("/verify-email")
        .acting_as(&user)
        .from("/verify-email")
        .await
        .assert_redirect_to("/verify-email")
        .assert_session_has("status", "verification-sent");

    app.patch("/account/email")
        .acting_as(&user)
        .from("/account")
        .form([("email", "new@example.com"), ("current_password", "a long secret")])
        .await
        .assert_redirect_to("/account")
        .assert_session_has("status", "email-updated");
    assert_eq!(User::find_or_fail(user.id).await?.email, "new@example.com");

    http.assert_sent_count(3);

    Ok(())
}

#[laravel::test]
async fn an_accepted_email_is_sent_whatever_its_answer_leaves_out(_app: Application) -> laravel::Result<()> {
    let email = mail::render(message())?;

    for answer in [
        json!({ "success": true, "errors": [], "messages": [], "result": {} }),
        json!({ "success": true, "result": null }),
        json!({ "success": true, "result": { "queued": ["guest@example.com"] } }),
    ] {
        let _http = cloudflare(answer.clone());

        let sent = transport().send(&email).await.expect("an accepted email is sent");

        assert_eq!(sent.id(), None, "{answer}");
    }

    let _http = cloudflare(client::response().status(200).body("accepted"));
    assert!(
        transport().send(&email).await.is_ok(),
        "a 200 is Cloudflare's acceptance"
    );

    let _http = cloudflare(json!({ "success": false, "errors": [], "result": null }));
    let error = transport().send(&email).await.unwrap_err();
    assert!(error.is::<Refused>());

    Ok(())
}
