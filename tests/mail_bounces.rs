use app::config::services::{CloudflareEmail, CloudflareEmailEvents};
use app::models::{Invitation, MediaKind, User, Wish};
use app::support::email_events::Queue;
use app::testing::Logged;
use laravel::http::Method;
use laravel::http::client::{self, HttpFake, Request};
use laravel::model::update;
use laravel::storage::{self, FakeDisk};
use laravel::testing::prelude::*;
use laravel::time::{Span, Timestamp, ToSpan};

const TOKEN: &str = "made-up-token";
const PULL: &str = "https://api.cloudflare.com/client/v4/accounts/made-up-account/queues/made-up-queue/messages/pull";
const ACK: &str = "https://api.cloudflare.com/client/v4/accounts/made-up-account/queues/made-up-queue/messages/ack";

/// As production: retention on, sending through Cloudflare with a made-up account, and its events queue, all faked.
fn reading_bounces() -> Application {
    app::testing::configure()
        .with_envs([
            ("STORAGE_EXPIRE", "true"),
            ("MAIL_MAILER", "cloudflare"),
            ("CLOUDFLARE_EMAIL_ACCOUNT_ID", "made-up-account"),
            ("CLOUDFLARE_EMAIL_API_TOKEN", TOKEN),
            ("CLOUDFLARE_EMAIL_EVENTS_QUEUE_ID", "made-up-queue"),
        ])
        .create()
}

fn days(days: i64) -> Span {
    (days * 24).hours()
}

/// Cloudflare accepts every email, gives these pulls in turn, then an empty queue, and acknowledges with `ack`.
fn cloudflare(pulls: Vec<serde_json::Value>, ack: impl Into<client::FakeHandler>) -> HttpFake {
    let mut sequence = client::sequence();
    for pull in pulls {
        sequence = sequence.push(pull);
    }

    client::fake()
        .with(
            "api.cloudflare.com/client/v4/accounts/made-up-account/email/sending/send",
            json!({
                "success": true,
                "errors": [],
                "messages": [],
                "result": { "message_id": "<made-up@example.com>", "delivered": ["couple@example.com"] },
            }),
        )
        .with(
            "api.cloudflare.com/client/v4/accounts/*/queues/*/messages/pull",
            sequence.when_empty(batch(Vec::new())),
        )
        .with("api.cloudflare.com/client/v4/accounts/*/queues/*/messages/ack", ack)
        .prevent_stray_requests()
}

fn acknowledged() -> serde_json::Value {
    json!({ "success": true, "errors": [], "messages": [], "result": { "ackCount": 1, "retryCount": 0, "warnings": {} } })
}

fn batch(messages: Vec<serde_json::Value>) -> serde_json::Value {
    json!({
        "success": true,
        "errors": [],
        "messages": [],
        "result": { "message_backlog_count": messages.len(), "messages": messages },
    })
}

/// A message as Queues gives one published as JSON: base64-encoded, published now.
fn message(lease_id: &str, event: &serde_json::Value) -> serde_json::Value {
    json!({
        "body": base64(event.to_string().as_bytes()),
        "id": format!("id-{lease_id}"),
        "timestamp_ms": laravel::now().timestamp().as_millisecond(),
        "attempts": 1,
        "metadata": { "CF-Content-Type": "json" },
        "lease_id": lease_id,
    })
}

fn event(kind: &str, recipient: &str, terminal: bool, bounce: Option<&str>) -> serde_json::Value {
    let mut payload = json!({
        "eventId": "0190d0c4-7ea1-7af2-8b88-c1d2e3f4a5b6",
        "messageId": "made-up-message",
        "sender": "no-reply@example.com",
        "recipient": recipient,
        "subject": "A notice",
        "terminal": terminal,
        "delivery": { "status": kind },
    });
    if let Some(bounce) = bounce {
        payload["bounce"] = json!({ "type": bounce, "classification": "permanent_failure", "reason": "550 5.1.1" });
    }

    json!({
        "type": format!("cf.email.sending.message.{kind}"),
        "source": { "type": "email.sending", "zoneId": "made-up-zone", "domain": "example.com" },
        "payload": payload,
        "metadata": { "accountId": "made-up-account", "eventSchemaVersion": 1 },
    })
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::new();
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0_u32, |n, (i, byte)| n | u32::from(*byte) << (16 - 8 * i));
        for i in 0..4 {
            if i <= chunk.len() {
                text.push(char::from(ALPHABET[(n >> (18 - 6 * i) & 63) as usize]));
            } else {
                text.push('=');
            }
        }
    }

    text
}

/// The lease ids each acknowledgement acknowledged and returned.
fn acknowledgements(http: &HttpFake) -> Vec<(Vec<String>, Vec<String>)> {
    let leases = |list: &serde_json::Value| -> Vec<String> {
        list.as_array()
            .into_iter()
            .flatten()
            .map(|entry| entry["lease_id"].as_str().expect("a lease").to_owned())
            .collect()
    };

    http.recorded()
        .iter()
        .filter(|(request, _)| request.url() == ACK)
        .map(|(request, _)| (leases(&request.data()["acks"]), leases(&request.data()["retries"])))
        .collect()
}

/// Posted as JSON to the queue, with the token as a bearer token. Compared without printing it.
fn authorised(request: &Request) -> bool {
    request.method() == Method::POST
        && request.header("authorization") == Some(&format!("Bearer {TOKEN}"))
        && request
            .header("content-type")
            .is_some_and(|value| value.starts_with("application/json"))
}

/// An invitation whose period ended 76 days ago with a guest's photo, and its owner.
async fn notice_due(disk: &FakeDisk) -> laravel::Result<(Invitation, Wish, User)> {
    let mut invitation = Invitation::factory().create().await?;
    invitation
        .set_expiry(Some(laravel::now().timestamp() - days(76)))
        .await?;
    let path = format!("invitations/{}/wishes/photo.png", invitation.id);
    disk.put(&path, "a guest's photo").await?;
    let wish = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .state(move |wish, _| {
            wish.media_kind(Some(MediaKind::Photo))
                .media_path(Some(path.clone()))
                .media_bytes(Some(15_u64))
        })
        .create()
        .await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    Ok((invitation, wish, owner))
}

async fn notice_sent_at(invitation: &Invitation) -> laravel::Result<Option<Timestamp>> {
    Ok(Invitation::find_or_fail(invitation.id).await?.files_notice_sent_at)
}

async fn stamp(invitation: &Invitation, at: Timestamp) -> laravel::Result<()> {
    let mut invitation = Invitation::find_or_fail(invitation.id).await?;
    update!(invitation {
        files_notice_sent_at: Some(at)
    })
    .await
}

#[laravel::test(app = reading_bounces)]
async fn a_bounced_notice_is_forgotten_and_sent_again_instead_of_removing(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let (invitation, wish, owner) = notice_due(&disk).await?;
    let before = Invitation::find_or_fail(invitation.id).await?;
    let bounced = event("bounced", &owner.email.to_uppercase(), true, Some("hard"));
    let http = cloudflare(vec![batch(vec![message("lease-1", &bounced)])], acknowledged());
    let logged = Logged::default();
    let _logging = tracing::subscriber::set_default(logged.clone());

    app.command("storage:expire")
        .await
        .assert_successful()
        .assert_error_output_contains("Sent 1 notices.");
    assert!(notice_sent_at(&invitation).await?.is_some());

    app.travel(1.hours());
    app.command("mail:bounces")
        .await
        .assert_successful()
        .assert_error_output_contains("Read 1 email events: 1 not delivered, and 1 retention notices forgotten")
        .assert_error_output_contains(&format!("Forgotten the notices of invitations {}.", invitation.id));

    let forgotten = Invitation::find_or_fail(invitation.id).await?;
    assert_eq!(forgotten.files_notice_sent_at, None);
    assert_eq!(forgotten.updated_at, before.updated_at);
    assert_eq!(acknowledgements(&http), [(vec!["lease-1".to_owned()], Vec::new())]);
    http.assert_sent(|request| {
        request.url() == PULL && authorised(request) && request.data()["batch_size"] == json!(100)
    });
    http.assert_sent(|request| request.url() == ACK && authorised(request));
    let lines = logged.lines();
    assert!(
        lines
            .iter()
            .all(|line| !line.to_lowercase().contains(&owner.email.to_lowercase()) && !line.contains(TOKEN)),
        "{lines:?}"
    );

    // Fourteen days on, the next run sends the notice again rather than removing what it announced.
    app.travel(days(14));
    app.command("storage:expire")
        .await
        .assert_successful()
        .assert_error_output_contains("Sent 1 notices. Removed 0 attachments of 0 invitations");
    assert!(notice_sent_at(&invitation).await?.is_some());
    let kept = Wish::find_or_fail(wish.id).await?;
    assert_eq!(kept.media_path, wish.media_path);
    disk.assert_exists(wish.media_path.as_deref().expect("it has one"))
        .await;

    Ok(())
}

#[laravel::test(app = reading_bounces)]
async fn a_bounce_for_an_address_with_no_recent_notice_changes_nothing(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let (old_notice, _, owner) = notice_due(&disk).await?;
    let (later_notice, _, later_owner) = notice_due(&disk).await?;
    let (_, _, unnotified_owner) = notice_due(&disk).await?;
    let now = laravel::now().timestamp();
    stamp(&old_notice, now - days(15)).await?;
    stamp(&later_notice, now + 2.hours()).await?;
    let (old_stamp, later_stamp) = (notice_sent_at(&old_notice).await?, notice_sent_at(&later_notice).await?);
    let http = cloudflare(
        vec![batch(vec![
            message("old", &event("bounced", &owner.email, true, Some("hard"))),
            message("later", &event("bounced", &later_owner.email, true, Some("hard"))),
            message(
                "unnotified",
                &event("bounced", &unnotified_owner.email, true, Some("hard")),
            ),
            message(
                "stranger",
                &event("bounced", "stranger@example.com", true, Some("hard")),
            ),
        ])],
        acknowledged(),
    );

    app.command("mail:bounces")
        .await
        .assert_successful()
        .assert_error_output_contains("Read 4 email events: 4 not delivered, and 0 retention notices forgotten");

    assert!(old_stamp.is_some() && later_stamp.is_some());
    assert_eq!(notice_sent_at(&old_notice).await?, old_stamp);
    assert_eq!(notice_sent_at(&later_notice).await?, later_stamp);
    assert_eq!(
        acknowledgements(&http),
        [(
            ["old", "later", "unnotified", "stranger"].map(str::to_owned).to_vec(),
            Vec::new()
        )]
    );

    Ok(())
}

#[laravel::test(app = reading_bounces)]
async fn delivered_deferred_soft_and_complained_events_are_acknowledged_and_left(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let (invitation, _, owner) = notice_due(&disk).await?;
    stamp(&invitation, laravel::now().timestamp()).await?;
    let sent_at = notice_sent_at(&invitation).await?;
    let http = cloudflare(
        vec![batch(vec![
            message("delivered", &event("delivered", &owner.email, true, None)),
            message("deferred", &event("deferred", &owner.email, false, Some("soft"))),
            message("soft", &event("bounced", &owner.email, false, Some("soft"))),
            message("complained", &event("complained", &owner.email, true, None)),
        ])],
        acknowledged(),
    );

    app.command("mail:bounces")
        .await
        .assert_successful()
        .assert_error_output_contains("Read 4 email events: 0 not delivered");

    assert!(sent_at.is_some());
    assert_eq!(notice_sent_at(&invitation).await?, sent_at);
    assert_eq!(acknowledgements(&http)[0].0.len(), 4);

    Ok(())
}

#[laravel::test(app = reading_bounces)]
async fn a_rejected_notice_and_one_published_as_text_are_forgotten(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let (rejected, _, owner) = notice_due(&disk).await?;
    let (as_text, _, text_owner) = notice_due(&disk).await?;
    stamp(&rejected, laravel::now().timestamp()).await?;
    stamp(&as_text, laravel::now().timestamp()).await?;
    let mut text = message("text", &event("bounced", &text_owner.email, true, Some("hard")));
    text["body"] = event("bounced", &text_owner.email, true, Some("hard"))
        .to_string()
        .into();
    let _http = cloudflare(
        vec![batch(vec![
            message("rejected", &event("rejected", &owner.email, true, None)),
            text,
        ])],
        acknowledged(),
    );

    app.command("mail:bounces")
        .await
        .assert_successful()
        .assert_error_output_contains("2 retention notices forgotten");

    assert_eq!(notice_sent_at(&rejected).await?, None);
    assert_eq!(notice_sent_at(&as_text).await?, None);

    Ok(())
}

#[laravel::test(app = reading_bounces)]
async fn a_message_that_isnt_an_event_is_returned_for_the_dead_letter_queue_and_fails_the_run(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let (invitation, _, owner) = notice_due(&disk).await?;
    stamp(&invitation, laravel::now().timestamp()).await?;
    let mut bounced = message("bounced", &event("bounced", &owner.email, true, Some("hard")));
    bounced["timestamp_ms"] = laravel::now().timestamp().as_millisecond().to_string().into();
    let http = cloudflare(
        vec![batch(vec![
            json!({ "body": "not base64, secret@example.com", "lease_id": "garbage", "timestamp_ms": 1 }),
            json!({ "body": base64(b"{\"no\":\"type\"}"), "lease_id": "typeless", "timestamp_ms": "soon" }),
            json!({ "body": 42, "lease_id": "number", "timestamp_ms": null }),
            json!({ "body": "secret@example.com", "attempts": 1 }),
            bounced,
        ])],
        acknowledged(),
    );
    let logged = Logged::default();
    let _logging = tracing::subscriber::set_default(logged.clone());

    app.command("mail:bounces")
        .await
        .assert_failed()
        .assert_error_output_contains("Read 1 email events: 1 not delivered, and 1 retention notices forgotten")
        .assert_error_output_contains("4 messages weren't email events")
        .assert_error_output_contains("moves each to the dead-letter queue");

    // The odd messages keep neither the rest of the batch from being read nor the event from being handled.
    assert_eq!(notice_sent_at(&invitation).await?, None);
    assert_eq!(
        acknowledgements(&http),
        [(
            vec!["bounced".to_owned()],
            ["garbage", "typeless", "number"].map(str::to_owned).to_vec()
        )]
    );
    let lines = logged.lines();
    assert!(
        lines.iter().all(|line| !line.contains("secret@example.com")),
        "{lines:?}"
    );

    Ok(())
}

#[laravel::test(app = reading_bounces)]
async fn an_event_that_cannot_be_handled_is_returned_while_the_rest_are_acknowledged(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let (handled, _, owner) = notice_due(&disk).await?;
    let (refused, _, _) = notice_due(&disk).await?;
    let mut refused_owner = User::find_or_fail(refused.user_id).await?;
    update!(refused_owner {
        email: "refused@example.com"
    })
    .await?;
    stamp(&handled, laravel::now().timestamp()).await?;
    stamp(&refused, laravel::now().timestamp()).await?;
    // The test database refuses to forget this owner's notices.
    laravel::db::query!(
        "CREATE TRIGGER refuse_forgetting BEFORE UPDATE OF files_notice_sent_at ON invitations
         WHEN OLD.user_id IN (SELECT id FROM users WHERE email = 'refused@example.com')
         BEGIN SELECT RAISE(ABORT, 'refused by the test'); END"
    )
    .unprepared()
    .await?;
    let http = cloudflare(
        vec![
            batch(vec![
                message("refused", &event("bounced", "refused@example.com", true, Some("hard"))),
                message("handled", &event("bounced", &owner.email, true, Some("hard"))),
                message("delivered", &event("delivered", &owner.email, true, None)),
            ]),
            batch(vec![message(
                "never-pulled",
                &event("delivered", &owner.email, true, None),
            )]),
        ],
        acknowledged(),
    );

    app.command("mail:bounces")
        .await
        .assert_failed()
        .assert_error_output_contains("1 email events could not be handled");

    assert_eq!(notice_sent_at(&handled).await?, None);
    assert!(notice_sent_at(&refused).await?.is_some());
    assert_eq!(
        acknowledgements(&http),
        [(
            ["handled", "delivered"].map(str::to_owned).to_vec(),
            vec!["refused".to_owned()]
        )]
    );
    http.assert_sent(|request| {
        request.url() == ACK && request.data()["retries"] == json!([{ "lease_id": "refused", "delay_seconds": 300 }])
    });
    // The run stops at the batch it returned an event from.
    assert_eq!(
        http.recorded()
            .iter()
            .filter(|(request, _)| request.url() == PULL)
            .count(),
        1
    );

    Ok(())
}

#[laravel::test(app = reading_bounces)]
async fn a_notice_stamped_up_to_an_hour_after_the_bounce_is_its_notice(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let (within, _, within_owner) = notice_due(&disk).await?;
    let (beyond, _, beyond_owner) = notice_due(&disk).await?;
    let now = laravel::now().timestamp();
    stamp(&within, now + 59.minutes()).await?;
    stamp(&beyond, now + 61.minutes()).await?;
    let _http = cloudflare(
        vec![batch(vec![
            message("within", &event("bounced", &within_owner.email, true, Some("hard"))),
            message("beyond", &event("bounced", &beyond_owner.email, true, Some("hard"))),
        ])],
        acknowledged(),
    );

    app.command("mail:bounces")
        .await
        .assert_successful()
        .assert_error_output_contains(&format!("Forgotten the notices of invitations {}.", within.id));

    assert_eq!(notice_sent_at(&within).await?, None);
    assert!(notice_sent_at(&beyond).await?.is_some());

    Ok(())
}

#[laravel::test(app = reading_bounces)]
async fn a_bounce_forgets_each_of_the_owners_recent_notices(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let (first, _, owner) = notice_due(&disk).await?;
    let (mut second, _, _) = notice_due(&disk).await?;
    update!(second { user_id: owner.id }).await?;
    let (mut removed, _, _) = notice_due(&disk).await?;
    update!(removed {
        user_id: owner.id,
        files_removed_at: Some(laravel::now().timestamp())
    })
    .await?;
    for invitation in [&first, &second, &removed] {
        stamp(invitation, laravel::now().timestamp()).await?;
    }
    let _http = cloudflare(
        vec![batch(vec![message(
            "bounced",
            &event("bounced", &owner.email, true, Some("hard")),
        )])],
        acknowledged(),
    );

    app.command("mail:bounces")
        .await
        .assert_successful()
        .assert_error_output_contains(&format!(
            "Forgotten the notices of invitations {}, {}.",
            first.id, second.id
        ));

    assert_eq!(notice_sent_at(&first).await?, None);
    assert_eq!(notice_sent_at(&second).await?, None);
    assert!(
        notice_sent_at(&removed).await?.is_some(),
        "a removal already done is left as it is"
    );

    Ok(())
}

#[laravel::test(app = reading_bounces)]
async fn a_new_address_forgets_the_notices_sent_to_the_old_one(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let _mail = laravel::mail::fake();
    let (notified, _, owner) = notice_due(&disk).await?;
    let (mut removed, _, _) = notice_due(&disk).await?;
    update!(removed {
        user_id: owner.id,
        files_removed_at: Some(laravel::now().timestamp())
    })
    .await?;
    let (someone_elses, _, _) = notice_due(&disk).await?;
    for invitation in [&notified, &removed, &someone_elses] {
        stamp(invitation, laravel::now().timestamp()).await?;
    }
    let before = Invitation::find_or_fail(notified.id).await?;

    app.patch("/account/email")
        .acting_as(&owner)
        .from("/account")
        .form([("email", "new-address@example.com"), ("current_password", "password")])
        .await
        .assert_redirect_to("/account");

    let forgotten = Invitation::find_or_fail(notified.id).await?;
    assert_eq!(forgotten.files_notice_sent_at, None);
    assert_eq!(forgotten.updated_at, before.updated_at);
    assert!(notice_sent_at(&removed).await?.is_some());
    assert!(notice_sent_at(&someone_elses).await?.is_some());

    Ok(())
}

#[laravel::test(app = reading_bounces)]
async fn a_failed_pull_is_reported_and_nothing_is_acknowledged(app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            "api.cloudflare.com/client/v4/accounts/*/queues/*/messages/pull",
            client::response().status(503).json(json!({
                "success": false,
                "errors": [{ "code": 10001, "message": "internal error" }],
                "messages": [],
            })),
        )
        .prevent_stray_requests();

    let run = app.command("mail:bounces").await;
    run.assert_failed()
        .assert_error_output_contains("Cloudflare Queues refused the pull with HTTP 503: 10001 internal error");
    assert!(!run.error_output().contains(TOKEN));
    assert!(!run.error_output().contains("made-up-account"));

    http.assert_not_sent(|request| request.url() == ACK);

    Ok(())
}

#[laravel::test(app = reading_bounces)]
async fn a_failed_acknowledgement_is_reported(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let (invitation, _, owner) = notice_due(&disk).await?;
    stamp(&invitation, laravel::now().timestamp()).await?;
    let _http = cloudflare(
        vec![batch(vec![message(
            "lease-1",
            &event("bounced", &owner.email, true, Some("hard")),
        )])],
        client::response().status(500),
    );

    app.command("mail:bounces")
        .await
        .assert_failed()
        .assert_error_output_contains("Cloudflare Queues refused the acknowledgement with HTTP 500");

    // Handled before the acknowledgement: the event is given out again, and reading it again changes nothing.
    assert_eq!(notice_sent_at(&invitation).await?, None);

    Ok(())
}

#[laravel::test]
async fn without_its_settings_it_reads_nothing_and_says_which(app: Application) -> laravel::Result<()> {
    let http = client::fake().prevent_stray_requests();

    app.command("mail:bounces")
        .await
        .assert_failed()
        .assert_error_output_contains(
            "The email events queue isn't configured: CLOUDFLARE_EMAIL_ACCOUNT_ID, CLOUDFLARE_EMAIL_API_TOKEN, CLOUDFLARE_EMAIL_EVENTS_QUEUE_ID unset.",
        );
    http.assert_sent_count(0);

    Ok(())
}

#[test]
fn the_token_is_never_in_debug_output() {
    let queue = Queue::new(
        &CloudflareEmail {
            account_id: Some("made-up-account".into()),
            api_token: Some(TOKEN.into()),
        },
        &CloudflareEmailEvents {
            queue_id: Some("made-up-queue".into()),
        },
    )
    .expect("the made-up settings are complete");

    let shown = format!("{queue:?}");
    assert!(!shown.contains(TOKEN));
    assert!(shown.contains("[hidden]"));
}
