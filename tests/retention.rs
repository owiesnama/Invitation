use app::mail::AttachmentsWillBeRemoved;
use app::models::{
    Entitlement, EntitlementEnd, EntitlementSource, Invitation, InvitationStatus, MediaKind, Package, User, Wish,
};
use app::support::retention::Expiry;
use app::testing::dashboard;
use laravel::db;
use laravel::http::client;
use laravel::mail;
use laravel::model::{create, update};
use laravel::storage::{self, FakeDisk};
use laravel::testing::prelude::*;
use laravel::time::{Span, Timestamp, ToSpan};

/// Switched on, with a mailer that delivers; tests fake it. Every app here that names Resend gives it an empty key,
/// which Resend refuses before reaching the network, so a send no fake records fails instead of leaving the machine.
fn retaining() -> Application {
    app::testing::configure()
        .with_envs([
            ("STORAGE_EXPIRE", "true"),
            ("MAIL_MAILER", "resend"),
            ("RESEND_API_KEY", ""),
        ])
        .create()
}

fn switched_on_with_the_log_mailer() -> Application {
    app::testing::configure().with_env("STORAGE_EXPIRE", "true").create()
}

fn with_a_mailer_but_switched_off() -> Application {
    app::testing::configure()
        .with_envs([("MAIL_MAILER", "resend"), ("RESEND_API_KEY", "")])
        .create()
}

/// Not faked: Resend without a key refuses every email before reaching the network.
fn with_a_broken_mailer() -> Application {
    app::testing::configure()
        .with_envs([
            ("STORAGE_EXPIRE", "true"),
            ("MAIL_MAILER", "resend"),
            ("RESEND_API_KEY", ""),
        ])
        .create()
}

/// Switched on, as production: sending through Cloudflare with a made-up account, which tests fake, and other email
/// queued for the worker.
fn retaining_through_cloudflare() -> Application {
    app::testing::configure()
        .with_envs([
            ("STORAGE_EXPIRE", "true"),
            ("QUEUE_CONNECTION", "database"),
            ("MAIL_MAILER", "cloudflare"),
            ("CLOUDFLARE_EMAIL_ACCOUNT_ID", "made-up-account"),
            ("CLOUDFLARE_EMAIL_API_TOKEN", "made-up-token"),
        ])
        .create()
}

fn retaining_with_its_own_domain() -> Application {
    app::testing::configure()
        .with_envs([
            ("STORAGE_EXPIRE", "true"),
            ("MAIL_MAILER", "resend"),
            ("RESEND_API_KEY", ""),
            ("INVITATION_DOMAINS", "owies-israa.test=owies-israa"),
        ])
        .create()
}

fn days(days: i64) -> Span {
    (days * 24).hours()
}

/// An invitation whose period ends now, with a guest's photo stored at its path, the couple's photo and its share
/// card.
async fn ending_now(disk: &FakeDisk) -> laravel::Result<(Invitation, Wish)> {
    let mut invitation = Invitation::factory().create().await?;
    invitation.set_expiry(Some(laravel::now().timestamp())).await?;
    let photo = format!("invitations/{}/photo-ab.jpg", invitation.id);
    disk.put(&photo, "the couple's photo").await?;
    update!(invitation {
        photo: Some(photo),
        photo_bytes: Some(18_u64)
    })
    .await?;
    disk.put(&format!("share-cards/{}/card.jpg", invitation.id), "a card")
        .await?;
    let wish = attach(disk, &invitation, "photo.png").await?;

    Ok((invitation, wish))
}

async fn attach(disk: &FakeDisk, invitation: &Invitation, name: &str) -> laravel::Result<Wish> {
    let path = format!("invitations/{}/wishes/{name}", invitation.id);
    disk.put(&path, "a guest's photo").await?;
    Wish::factory()
        .for_(Wish::invitation, invitation)
        .state(move |wish, _| {
            wish.media_kind(Some(MediaKind::Photo))
                .media_path(Some(path.clone()))
                .media_bytes(Some(15_u64))
        })
        .create()
        .await
}

async fn fresh(invitation: &Invitation) -> laravel::Result<Invitation> {
    Invitation::find_or_fail(invitation.id).await
}

/// Checks the wish still has its attachment, and its file is stored.
async fn assert_kept(disk: &FakeDisk, wish: &Wish) -> laravel::Result<()> {
    let now = Wish::find_or_fail(wish.id).await?;
    assert_eq!(now.media_path, wish.media_path);
    disk.assert_exists(wish.media_path.as_deref().expect("it has one"))
        .await;

    Ok(())
}

async fn assert_removed(disk: &FakeDisk, wish: &Wish) -> laravel::Result<()> {
    let now = Wish::find_or_fail(wish.id).await?;
    assert_eq!((now.media_path, now.media_kind, now.media_bytes), (None, None, None));
    assert_eq!(
        (now.name.as_str(), now.message.as_str()),
        (wish.name.as_str(), wish.message.as_str())
    );
    disk.assert_missing(wish.media_path.as_deref().expect("it had one"))
        .await;

    Ok(())
}

#[laravel::test]
async fn nothing_is_sent_or_removed_while_switched_off_with_the_log_mailer(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let mail = mail::fake();
    let (due_notice, wish) = ending_now(&disk).await?;
    let (mut due_removal, notified_wish) = ending_now(&disk).await?;
    update!(due_removal {
        files_notice_sent_at: Some(laravel::now().timestamp())
    })
    .await?;

    app.travel(days(90));
    app.command("storage:expire")
        .await
        .assert_successful()
        .assert_error_output_contains("1 invitations are due the notice")
        .assert_error_output_contains("1 invitations are due the removal")
        .assert_output_contains(&due_notice.slug)
        .assert_output_contains(&due_removal.slug)
        .assert_error_output_contains(
            "Nothing was sent or removed: STORAGE_EXPIRE is off, and the mailer is `log` or not one that delivers, so no notice would reach the couple.",
        );

    mail.assert_nothing_sent();
    assert_eq!(fresh(&due_notice).await?.files_notice_sent_at, None);
    assert_eq!(fresh(&due_removal).await?.files_removed_at, None);
    assert_kept(&disk, &wish).await?;
    assert_kept(&disk, &notified_wish).await?;

    Ok(())
}

#[laravel::test(app = switched_on_with_the_log_mailer)]
async fn switched_on_it_still_waits_for_a_real_mailer(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let mail = mail::fake();
    let (invitation, wish) = ending_now(&disk).await?;

    app.travel(days(76));
    app.command("storage:expire")
        .await
        .assert_successful()
        .assert_error_output_contains("Nothing was sent or removed: the mailer is `log`");

    mail.assert_nothing_sent();
    assert_eq!(fresh(&invitation).await?.files_notice_sent_at, None);
    assert_kept(&disk, &wish).await?;

    Ok(())
}

#[laravel::test(app = with_a_mailer_but_switched_off)]
async fn a_real_mailer_alone_does_not_switch_it_on(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let mail = mail::fake();
    let (invitation, _) = ending_now(&disk).await?;

    app.travel(days(76));
    app.command("storage:expire")
        .await
        .assert_successful()
        .assert_error_output_contains("Nothing was sent or removed: STORAGE_EXPIRE is off.");

    mail.assert_nothing_sent();
    assert_eq!(fresh(&invitation).await?.files_notice_sent_at, None);

    Ok(())
}

#[laravel::test(app = retaining)]
async fn the_couple_are_told_76_days_after_the_period_once(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let mail = mail::fake();
    let (invitation, wish) = ending_now(&disk).await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let before = fresh(&invitation).await?;
    let ends = before.expires_at.expect("it ends");

    app.travel(days(75));
    app.command("storage:expire")
        .await
        .assert_successful()
        .assert_error_output_contains("0 invitations are due the notice");
    mail.assert_nothing_sent();

    app.travel(days(1));
    app.command("storage:expire")
        .await
        .assert_successful()
        .assert_error_output_contains("Sent 1 notices. Removed 0 attachments of 0 invitations");
    mail.assert_sent_where::<AttachmentsWillBeRemoved>(|sent| {
        let notice = sent.mailable();
        sent.has_to(&owner.email)
            && notice.attachments == 1
            && notice.url
                == format!(
                    "http://localhost:8000/dashboard/invitations/{}/wishes?with_media=true",
                    invitation.slug
                )
    });
    let notified = fresh(&invitation).await?;
    let sent_at = notified.files_notice_sent_at.expect("the notice is stamped");
    // The platform's stamp isn't the couple's change, which the list of invitations shows.
    assert_eq!(notified.updated_at, before.updated_at);
    let removed_from = app::support::retention::removal_from(&notified).expect("it ends");
    assert_eq!(removed_from, sent_at.checked_add(days(14))?);
    assert!(removed_from >= ends.checked_add(days(90))?);

    app.travel(days(5));
    app.command("storage:expire").await.assert_successful();
    mail.assert_sent_times::<AttachmentsWillBeRemoved>(1);
    assert_kept(&disk, &wish).await?;

    Ok(())
}

#[laravel::test(app = retaining)]
async fn attachments_are_removed_90_days_after_the_period_once_the_notice_is_14_days_old(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let _mail = mail::fake();
    let (invitation, wish) = ending_now(&disk).await?;
    let second = attach(&disk, &invitation, "second.png").await?;
    let message_only = Wish::factory().for_(Wish::invitation, &invitation).create().await?;
    let before = fresh(&invitation).await?;

    app.travel(days(76));
    app.command("storage:expire").await.assert_successful();
    app.travel(days(13));
    app.command("storage:expire")
        .await
        .assert_successful()
        .assert_error_output_contains("0 invitations are due the removal");
    assert_kept(&disk, &wish).await?;

    app.travel(days(1));
    app.command("storage:expire")
        .await
        .assert_successful()
        .assert_output_contains(&invitation.slug)
        .assert_error_output_contains("Removed 2 attachments of 1 invitations");

    assert_removed(&disk, &wish).await?;
    assert_removed(&disk, &second).await?;
    let removed = fresh(&invitation).await?;
    assert!(removed.files_removed_at.is_some());
    assert_eq!(removed.updated_at, before.updated_at);
    assert_eq!(removed.storage_used().await?.total(), 18);
    disk.assert_exists(removed.photo.as_deref().expect("the photo stays"))
        .await;
    disk.assert_exists(&format!("share-cards/{}/card.jpg", invitation.id))
        .await;
    assert_eq!(Wish::find_or_fail(message_only.id).await?.message, message_only.message);

    app.travel(days(1));
    app.command("storage:expire")
        .await
        .assert_successful()
        .assert_error_output_contains("0 invitations are due the removal");

    Ok(())
}

#[laravel::test(app = retaining)]
async fn a_late_notice_still_gives_the_couple_14_days(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let _mail = mail::fake();
    let (_, wish) = ending_now(&disk).await?;

    // Switched on long after the period: the notice goes now, and removal waits for it...
    app.travel(days(100));
    app.command("storage:expire")
        .await
        .assert_successful()
        .assert_error_output_contains("Sent 1 notices. Removed 0 attachments");
    app.travel(days(13));
    app.command("storage:expire").await.assert_successful();
    assert_kept(&disk, &wish).await?;

    app.travel(days(1));
    app.command("storage:expire")
        .await
        .assert_successful()
        .assert_error_output_contains("Removed 1 attachments of 1 invitations");
    assert_removed(&disk, &wish).await?;

    Ok(())
}

#[laravel::test(app = retaining_through_cloudflare)]
async fn cloudflare_is_a_mailer_that_delivers(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let http = client::fake()
        .with(
            "api.cloudflare.com/client/v4/accounts/made-up-account/email/sending/send",
            json!({
                "success": true,
                "errors": [],
                "messages": [],
                "result": { "message_id": "<made-up@example.com>", "delivered": ["couple@example.com"] },
            }),
        )
        .prevent_stray_requests();
    let (invitation, wish) = ending_now(&disk).await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    app.travel(days(76));
    app.command("storage:expire")
        .await
        .assert_successful()
        .assert_error_output_contains("Sent 1 notices.");

    http.assert_sent_count(1);
    http.assert_sent(|request| request.data()["to"] == json!([{ "address": owner.email, "name": owner.name }]));
    assert!(fresh(&invitation).await?.files_notice_sent_at.is_some());
    assert_kept(&disk, &wish).await?;
    assert_eq!(queued_jobs().await?, 0, "the notice is sent, not queued");

    Ok(())
}

async fn queued_jobs() -> laravel::Result<i64> {
    Ok(db::query!("SELECT COUNT(*) FROM jobs")
        .scalar::<i64>()
        .await?
        .unwrap_or(0))
}

#[laravel::test(app = retaining_through_cloudflare)]
async fn a_notice_cloudflare_cannot_take_yet_is_neither_stamped_nor_queued(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let http = client::fake()
        .with(
            "api.cloudflare.com/client/v4/accounts/made-up-account/email/sending/send",
            client::response().status(503).json(json!({
                "success": false,
                "errors": [{ "code": 10002, "message": "email.sending.error.internal_server" }],
                "messages": [],
                "result": null,
            })),
        )
        .prevent_stray_requests();
    let (invitation, wish) = ending_now(&disk).await?;

    app.travel(days(76));
    app.command("storage:expire")
        .await
        .assert_failed()
        .assert_error_output_contains("1 notices could not be sent");

    http.assert_sent_count(1);
    assert_eq!(fresh(&invitation).await?.files_notice_sent_at, None);
    assert_eq!(queued_jobs().await?, 0);
    assert_kept(&disk, &wish).await?;

    Ok(())
}

#[laravel::test(app = retaining_through_cloudflare)]
async fn a_notice_cloudflare_queued_counts_as_accepted(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let http = client::fake()
        .with(
            "api.cloudflare.com/client/v4/accounts/made-up-account/email/sending/send",
            json!({
                "success": true,
                "errors": [],
                "messages": [],
                "result": {
                    "message_id": "<made-up@example.com>",
                    "delivered": [],
                    "queued": ["couple@example.com"],
                    "permanent_bounces": [],
                    "suppressed_recipients": [],
                },
            }),
        )
        .prevent_stray_requests();
    let (invitation, wish) = ending_now(&disk).await?;

    app.travel(days(76));
    app.command("storage:expire")
        .await
        .assert_successful()
        .assert_error_output_contains("Sent 1 notices.");

    http.assert_sent_count(1);
    assert!(fresh(&invitation).await?.files_notice_sent_at.is_some());
    assert_kept(&disk, &wish).await?;

    Ok(())
}

#[laravel::test(app = with_a_broken_mailer)]
async fn a_notice_that_fails_to_send_is_not_stamped_and_nothing_is_removed(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let (invitation, wish) = ending_now(&disk).await?;

    app.travel(days(76));
    app.command("storage:expire")
        .await
        .assert_failed()
        .assert_error_output_contains("1 notices could not be sent and 0 files could not be deleted");
    assert_eq!(fresh(&invitation).await?.files_notice_sent_at, None);

    app.travel(days(60));
    app.command("storage:expire")
        .await
        .assert_failed()
        .assert_error_output_contains("0 invitations are due the removal");
    assert_eq!(fresh(&invitation).await?.files_removed_at, None);
    assert_kept(&disk, &wish).await?;

    Ok(())
}

#[laravel::test(app = retaining)]
async fn a_new_period_after_the_notice_forgets_it(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let mail = mail::fake();
    let (mut invitation, wish) = ending_now(&disk).await?;

    app.travel(days(76));
    app.command("storage:expire").await.assert_successful();
    assert!(fresh(&invitation).await?.files_notice_sent_at.is_some());

    let package = Package::find_by_slug("premium").await?.expect("the package exists");
    let mut invitation_now = fresh(&invitation).await?;
    Entitlement::grant(&mut invitation_now, &package, package.price, "Bought again")
        .await?
        .expect("a period that is over starts again");
    invitation = fresh(&invitation).await?;
    assert_eq!(
        (invitation.files_notice_sent_at, invitation.files_removed_at),
        (None, None)
    );

    app.travel(days(30));
    app.command("storage:expire")
        .await
        .assert_successful()
        .assert_error_output_contains("Sent 0 notices. Removed 0 attachments of 0 invitations");
    mail.assert_sent_times::<AttachmentsWillBeRemoved>(1);
    assert_kept(&disk, &wish).await?;

    Ok(())
}

#[laravel::test(app = retaining)]
async fn a_period_changed_after_the_listing_removes_nothing(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let _mail = mail::fake();
    let (invitation, wish) = ending_now(&disk).await?;
    app.travel(days(76));
    app.command("storage:expire").await.assert_successful();
    app.travel(days(14));

    let expiry = Expiry::take().await?;
    assert_eq!(expiry.removals.len(), 1);
    fresh(&invitation)
        .await?
        .set_expiry(Some(laravel::now().timestamp().checked_add(days(30))?))
        .await?;

    assert_eq!(expiry.remove().await?.invitations, 0);
    assert_kept(&disk, &wish).await?;
    assert_eq!(fresh(&invitation).await?.files_removed_at, None);

    Ok(())
}

#[laravel::test(app = retaining)]
async fn unpublished_and_archived_invitations_whose_period_is_over_are_included(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let mail = mail::fake();
    let (mut unpublished, unpublished_wish) = ending_now(&disk).await?;
    unpublished.move_to(InvitationStatus::Unpublished).await?;
    let (mut archived, archived_wish) = ending_now(&disk).await?;
    archived.move_to(InvitationStatus::Archived).await?;

    app.travel(days(76));
    app.command("storage:expire")
        .await
        .assert_successful()
        .assert_error_output_contains("Sent 2 notices");
    mail.assert_sent_times::<AttachmentsWillBeRemoved>(2);

    app.travel(days(14));
    app.command("storage:expire")
        .await
        .assert_successful()
        .assert_error_output_contains("Removed 2 attachments of 2 invitations");
    assert_removed(&disk, &unpublished_wish).await?;
    assert_removed(&disk, &archived_wish).await?;

    Ok(())
}

#[laravel::test(app = retaining)]
async fn a_refunded_invitation_keeps_its_attachments(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let mail = mail::fake();
    let invitation = Invitation::factory().with_package("basic").create().await?;
    let wish = attach(&disk, &invitation, "photo.png").await?;
    let mut invitation = fresh(&invitation).await?;
    Entitlement::end_for(&mut invitation, EntitlementEnd::Refunded, "Refunded")
        .await?
        .then_some(())
        .expect("it had a package");
    assert_eq!(fresh(&invitation).await?.expires_at, None);

    app.travel(days(400));
    app.command("storage:expire")
        .await
        .assert_successful()
        .assert_error_output_contains("0 invitations are due the notice")
        .assert_error_output_contains("0 invitations are due the removal");
    mail.assert_nothing_sent();
    assert_kept(&disk, &wish).await?;

    Ok(())
}

#[laravel::test(app = retaining_with_its_own_domain)]
async fn kept_and_complimentary_invitations_are_never_touched(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let mail = mail::fake();
    let (mut kept, kept_wish) = ending_now(&disk).await?;
    update!(kept { slug: "owies-israa" }).await?;
    let (gift, gift_wish) = ending_now(&disk).await?;
    create!(Entitlement {
        invitation_id: gift.id,
        package_id: None::<u64>,
        snapshot: "{}",
        paid: 0_u64,
        paid_currency: app::support::money::Unit::Usd,
        source: EntitlementSource::Complimentary,
        note: "A gift",
        started_at: laravel::now().timestamp(),
    })
    .await?;
    // As if a notice had gone out before they were protected.
    for invitation in [&kept, &gift] {
        let mut invitation = fresh(invitation).await?;
        update!(invitation {
            files_notice_sent_at: Some(laravel::now().timestamp())
        })
        .await?;
    }

    app.travel(days(120));
    app.command("storage:expire")
        .await
        .assert_successful()
        .assert_error_output_contains("Never touched:")
        .assert_output_contains("owies-israa")
        .assert_output_contains("kept by the configuration")
        .assert_output_contains(&gift.slug)
        .assert_output_contains("complimentary")
        .assert_error_output_contains("Sent 0 notices. Removed 0 attachments of 0 invitations");

    mail.assert_nothing_sent();
    assert_kept(&disk, &kept_wish).await?;
    assert_kept(&disk, &gift_wish).await?;
    assert_eq!(fresh(&kept).await?.files_removed_at, None);

    Ok(())
}

async fn assert_removal(app: &Application, invitation: &Invitation, owner: &User, removal: serde_json::Value) {
    app.get(dashboard(invitation, "/package"))
        .acting_as(owner)
        .await
        .assert_inertia()
        .component("Dashboard/Package")
        .equals("storage.retention", true)
        .equals("storage.removal", removal);
}

#[laravel::test(app = retaining)]
async fn the_dashboard_shows_when_attachments_will_be_removed_and_that_they_were(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let _mail = mail::fake();
    let (mut invitation, _) = ending_now(&disk).await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    invitation
        .set_expiry(Some(laravel::now().timestamp().checked_add(days(1))?))
        .await?;
    let ends = fresh(&invitation).await?.expires_at.expect("it ends");

    assert_removal(&app, &invitation, &owner, json!(null)).await;

    app.travel(days(2));
    assert_removal(
        &app,
        &invitation,
        &owner,
        json!({ "removed_from": ends.checked_add(days(90))?, "removed_at": null }),
    )
    .await;

    app.travel(days(76));
    app.command("storage:expire").await.assert_successful();
    app.travel(days(14));
    app.command("storage:expire")
        .await
        .assert_successful()
        .assert_error_output_contains("Removed 1 attachments of 1 invitations");
    let removed_at = fresh(&invitation).await?.files_removed_at.expect("they were removed");
    assert_removal(
        &app,
        &invitation,
        &owner,
        json!({ "removed_from": null, "removed_at": removed_at }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn the_dashboard_promises_no_removal_while_retention_is_off(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let (invitation, _) = ending_now(&disk).await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    app.travel(days(80));
    app.get(dashboard(&invitation, "/package"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("storage.retention", false)
        .equals("storage.removal", json!(null));

    Ok(())
}

#[laravel::test]
async fn the_notice_reads_in_arabic_then_english(_app: Application) -> laravel::Result<()> {
    let email = mail::render(AttachmentsWillBeRemoved {
        name: "Sara".into(),
        names_ar: "سارة وعمر".into(),
        names_en: "Sara & Omar".into(),
        attachments: 12,
        removed_from_ar: "15 أبريل 2027".into(),
        removed_from_en: "15 April 2027".into(),
        url: "https://example.test/dashboard/invitations/sara-omar/wishes?with_media=true".into(),
        reply_to: Vec::new(),
    })?;

    assert_eq!(
        email.subject(),
        "ستُحذف مرفقات ضيوفك قريباً · Your guests' attachments will soon be removed"
    );
    let html = email.html().expect("an HTML body");
    let arabic = html.find("ابتداءً من 15 أبريل 2027").expect("the Arabic date");
    let english = html
        .find("will be removed from 15 April 2027")
        .expect("the English date");
    assert!(arabic < english, "Arabic comes first");
    assert!(html.contains("سارة وعمر") && html.contains("Sara &amp; Omar"));
    assert!(html.contains("وعددها 12") && html.contains("the 12 photos"));
    assert!(html.contains("https://example.test/dashboard/invitations/sara-omar/wishes?with_media=true"));
    assert!(email.text().expect("a text body").contains("15 April 2027"));

    Ok(())
}

#[laravel::test(app = retaining)]
async fn the_notice_names_the_day_in_the_weddings_time_zone(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let mail = mail::fake();
    let (mut invitation, _) = ending_now(&disk).await?;
    // 22:00 UTC is already the next day in Riyadh, the placeholder's time zone.
    let ends: Timestamp = "2027-03-01T22:00:00Z".parse()?;
    invitation.set_expiry(Some(ends)).await?;

    app.travel_to(ends.checked_add(days(76))?);
    app.command("storage:expire").await.assert_successful();

    mail.assert_sent_where::<AttachmentsWillBeRemoved>(|sent| {
        sent.mailable().removed_from_ar == "31 مايو 2027" && sent.mailable().removed_from_en == "31 May 2027"
    });

    Ok(())
}

/// Marks the invitation as notified and removed, as a run long after its period would have.
async fn stamped(invitation: &Invitation) -> laravel::Result<Invitation> {
    let mut invitation = fresh(invitation).await?;
    let now = laravel::now().timestamp();
    update!(invitation {
        files_notice_sent_at: Some(now),
        files_removed_at: Some(now)
    })
    .await?;

    Ok(invitation)
}

async fn assert_forgotten(invitation: &Invitation) -> laravel::Result<()> {
    let invitation = fresh(invitation).await?;
    assert_eq!(
        (invitation.files_notice_sent_at, invitation.files_removed_at),
        (None, None)
    );

    Ok(())
}

#[laravel::test]
async fn every_change_to_the_period_forgets_the_notice_and_removal(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;

    stamped(&invitation).await?;
    app.command(&format!("invitation:expire {} --at=2030-01-01", invitation.slug))
        .await
        .assert_successful();
    assert_forgotten(&invitation).await?;

    stamped(&invitation).await?;
    app.command(&format!("invitation:expire {} --never", invitation.slug))
        .await
        .assert_successful();
    assert_forgotten(&invitation).await?;

    stamped(&invitation).await?;
    app.command(&format!(
        "package:grant {} basic --paid=99 --note=Paid --force",
        invitation.slug
    ))
    .await
    .assert_successful();
    assert_forgotten(&invitation).await?;

    stamped(&invitation).await?;
    app.command(&format!(
        "package:end {} --reason=refunded --note=Refunded --force",
        invitation.slug
    ))
    .await
    .assert_successful();
    assert_forgotten(&invitation).await?;

    Ok(())
}

#[laravel::test(app = retaining)]
async fn nothing_is_sent_or_removed_while_the_owners_email_is_unconfirmed(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let mail = mail::fake();
    let (invitation, wish) = ending_now(&disk).await?;
    // As after a change of address, which asks for it to be confirmed again.
    let mut owner = User::find_or_fail(invitation.user_id).await?;
    update!(owner {
        email_verified_at: None::<Timestamp>
    })
    .await?;

    app.travel(days(120));
    app.command("storage:expire")
        .await
        .assert_successful()
        .assert_error_output_contains("1 invitations are due the notice, waiting for a confirmed email")
        .assert_output_contains(&invitation.slug)
        .assert_error_output_contains("0 invitations are due the notice that")
        .assert_error_output_contains("Sent 0 notices. Removed 0 attachments of 0 invitations");
    mail.assert_nothing_sent();
    assert_eq!(fresh(&invitation).await?.files_notice_sent_at, None);
    assert_kept(&disk, &wish).await?;

    update!(owner {
        email_verified_at: Some(laravel::now().timestamp())
    })
    .await?;
    app.command("storage:expire")
        .await
        .assert_successful()
        .assert_error_output_contains("Sent 1 notices");
    mail.assert_sent_to::<AttachmentsWillBeRemoved>(&owner);

    Ok(())
}

#[laravel::test(app = retaining)]
async fn a_notice_is_not_sent_to_an_address_unconfirmed_since_the_listing(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let mail = mail::fake();
    let (invitation, _) = ending_now(&disk).await?;
    app.travel(days(76));

    let expiry = Expiry::take().await?;
    assert_eq!(expiry.notices.len(), 1);
    let mut owner = User::find_or_fail(invitation.user_id).await?;
    update!(owner {
        email_verified_at: None::<Timestamp>
    })
    .await?;

    assert_eq!(expiry.notify().await.unconfirmed, 1);
    mail.assert_nothing_sent();
    assert_eq!(fresh(&invitation).await?.files_notice_sent_at, None);

    Ok(())
}

#[laravel::test(app = retaining)]
async fn nothing_is_stamped_or_removed_when_no_attachment_is_left(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let _mail = mail::fake();
    let (invitation, wish) = ending_now(&disk).await?;
    app.travel(days(76));
    app.command("storage:expire").await.assert_successful();
    app.travel(days(14));

    // The couple removed it after the notice: the run finds nothing to remove.
    let expiry = Expiry::take().await?;
    assert_eq!(expiry.removals.len(), 1);
    let mut removed_by_the_couple = Wish::find_or_fail(wish.id).await?;
    update!(removed_by_the_couple {
        media_kind: None::<MediaKind>,
        media_path: None::<String>,
        media_bytes: None::<u64>
    })
    .await?;
    assert_eq!(expiry.remove().await?, Default::default());
    assert_eq!(fresh(&invitation).await?.files_removed_at, None);

    app.command("storage:expire")
        .await
        .assert_successful()
        .assert_error_output_contains("0 invitations are due the removal")
        .assert_error_output_contains("Removed 0 attachments of 0 invitations");
    assert_eq!(fresh(&invitation).await?.files_removed_at, None);

    Ok(())
}
