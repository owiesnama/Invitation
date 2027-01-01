//! Runs the migration that moves the single-wedding site into its invitation on a database as the site left it:
//! `tests/fixtures/before-invitations.sql` is that schema, dumped from the app before invitations existed.

use std::sync::atomic::{AtomicU32, Ordering};

use laravel::testing::prelude::*;
use laravel::{db, storage};

const OWNER: &str = "israa@example.com";

static DATABASES: AtomicU32 = AtomicU32::new(0);

#[derive(Debug, PartialEq, db::FromRow)]
struct LegacyWish {
    id: i64,
    name: String,
    message: String,
    status: String,
    media_kind: Option<String>,
    media_path: Option<String>,
    media_status: String,
    message_is_public: bool,
    media_is_public: bool,
}

fn before_invitations() -> Application {
    on_a_database_of_its_own(None)
}

fn naming_the_owner() -> Application {
    on_a_database_of_its_own(Some("Israa@Example.com"))
}

fn naming_nobody_who_exists() -> Application {
    on_a_database_of_its_own(Some("someone@example.com"))
}

fn on_a_database_of_its_own(owner: Option<&str>) -> Application {
    let path = std::env::temp_dir().join(format!(
        "invitation-before-{}-{}.sqlite",
        std::process::id(),
        DATABASES.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = std::fs::remove_file(&path);

    let mut app = app::testing::on_database(&format!("sqlite://{}?mode=rwc", path.display()));
    if let Some(owner) = owner {
        app = app.with_env("LEGACY_INVITATION_OWNER", owner);
    }

    app.create()
}

/// Build the schema as it was, then the site's data on it.
async fn the_site_as_it_was(users: &[&str], wishes: bool) -> laravel::Result<Vec<LegacyWish>> {
    let connection = db::default_connection()?;

    for statement in include_str!("fixtures/before-invitations.sql").split(";\n") {
        let statement = statement.trim();
        if statement.is_empty()
            || statement.starts_with("PRAGMA")
            || statement == "BEGIN TRANSACTION"
            || statement == "COMMIT"
        {
            continue;
        }
        connection.query(statement).statement().await?;
    }

    for &email in users {
        db::query!("INSERT INTO users (name, email, password) VALUES ('Account', {email}, 'secret')")
            .statement()
            .await?;
    }

    if wishes {
        db::query!(
            "INSERT INTO wishes (name, message, status, media_kind, media_path, media_status, message_is_public, media_is_public) VALUES
                ('Khalid', 'Mabrouk!', 'approved', 'photo', 'wishes/khalid.jpg', 'approved', 1, 1),
                ('Huda', 'For the couple alone', 'pending', NULL, NULL, 'pending', 0, 1),
                ('Sara', 'A voice note', 'rejected', 'audio', 'wishes/sara.webm', 'approved', 1, 0)"
        )
        .statement()
        .await?;
    }

    wishes_now().await
}

async fn wishes_now() -> laravel::Result<Vec<LegacyWish>> {
    db::query!(
        "SELECT id, name, message, status, media_kind, media_path, media_status, message_is_public, media_is_public
         FROM wishes ORDER BY id"
    )
    .select_as()
    .await
}

async fn invitations_table_exists() -> laravel::Result<bool> {
    Ok(
        db::query!("SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'invitations'")
            .scalar::<String>()
            .await?
            .is_some(),
    )
}

#[laravel::test(app = before_invitations)]
async fn the_wedding_moves_into_its_invitation_with_every_wish_as_it_was(app: Application) -> laravel::Result<()> {
    let before = the_site_as_it_was(&[OWNER], true).await?;
    db::query!("INSERT INTO settings (key, value) VALUES ('theme', 'emerald')")
        .statement()
        .await?;

    app.command("migrate").await.assert_successful();

    let (owner, slug, theme, details) = db::query!("SELECT user_id, slug, theme, details FROM invitations")
        .select_one_as::<(i64, String, String, String)>()
        .await?
        .expect("the invitation was created");
    assert_eq!(owner, 1);
    assert_eq!(slug, "owies-israa");
    assert_eq!(theme, "emerald");

    // The site never saved details, so it keeps the ones it has always shown.
    let details: serde_json::Value = serde_json::from_str(&details)?;
    assert_eq!(details["groom"]["en"], "Owies");
    assert_eq!(details["agenda"][0]["place"]["ar"], "قصر الأميري");

    // The builder's columns arrive empty, so the wedding reads and plays as it did.
    let builder = db::query!("SELECT draft, theme_settings, photo, music FROM invitations")
        .select_one_as::<(Option<String>, Option<String>, Option<String>, Option<String>)>()
        .await?;
    assert_eq!(builder, Some((None, None, None, None)));

    // Its guests are already visiting, so it stays published, with no end.
    // ...and its couple keep wishes open after the day.
    // ...and it takes no RSVPs until they turn them on, so guests see nothing new.
    let lifecycle = db::query!("SELECT status, expires_at, wishes_stay_open, takes_rsvps FROM invitations")
        .select_one_as::<(String, Option<String>, bool, bool)>()
        .await?;
    assert_eq!(lifecycle, Some(("published".to_string(), None, true, false)));
    let answers = db::query!("SELECT COUNT(*) FROM rsvps").scalar::<i64>().await?;
    assert_eq!(answers, Some(0));

    // ...and it keeps everything it had, with no end, without a package to buy.
    let given = db::query!("SELECT invitation_id, package_id, paid, source, ended_at FROM entitlements")
        .select_as::<(i64, Option<i64>, i64, String, Option<String>)>()
        .await?;
    assert_eq!(given, [(1, None, 0, "complimentary".to_string(), None)]);
    let granted = app::models::Entitlement::query()
        .first()
        .await?
        .expect("it has one")
        .package();
    assert_eq!(granted.limits, app::models::Limits::default());

    assert_eq!(wishes_now().await?, before);
    // The storage columns arrive empty, for `storage:measure` to fill.
    let unmeasured = db::query!("SELECT COUNT(*) FROM wishes WHERE media_bytes IS NULL")
        .scalar::<i64>()
        .await?;
    assert_eq!(unmeasured, Some(3));
    let storage = db::query!("SELECT photo_bytes, files_notice_sent_at, files_removed_at FROM invitations")
        .select_one_as::<(Option<i64>, Option<String>, Option<String>)>()
        .await?;
    assert_eq!(storage, Some((None, None, None)));
    let unowned = db::query!("SELECT COUNT(*) FROM wishes WHERE invitation_id IS NOT 1")
        .scalar::<i64>()
        .await?;
    assert_eq!(unowned, Some(0));

    // Its wedding day is over, so its dashboard opens on the wishes, as it did before the tabs.
    let now = laravel::now().timestamp();
    db::query!("UPDATE users SET email_verified_at = {now}, created_at = {now}, updated_at = {now}")
        .update()
        .await?;
    let owner = app::models::User::find_or_fail(1).await?;
    let invitation = app::models::Invitation::find_by_slug("owies-israa")
        .await?
        .expect("the invitation was created");
    app.get(app::testing::dashboard(&invitation, ""))
        .acting_as(&owner)
        .await
        .assert_redirect_to(app::testing::dashboard(&invitation, "/wishes"));

    Ok(())
}

#[laravel::test(app = before_invitations)]
async fn details_the_couple_saved_move_with_them(app: Application) -> laravel::Result<()> {
    the_site_as_it_was(&[OWNER], false).await?;
    let saved = r#"{"groom":{"en":"Saved","ar":"محفوظ"}}"#;
    db::query!("INSERT INTO settings (key, value) VALUES ('wedding', {saved})")
        .statement()
        .await?;

    app.command("migrate").await.assert_successful();

    let details = db::query!("SELECT details FROM invitations").scalar::<String>().await?;
    assert_eq!(details.as_deref(), Some(saved));

    Ok(())
}

#[laravel::test(app = before_invitations)]
async fn with_several_accounts_the_owner_must_be_named(app: Application) -> laravel::Result<()> {
    let before = the_site_as_it_was(&["owies@example.com", OWNER], true).await?;

    app.command("migrate")
        .await
        .assert_failed()
        .assert_error_output_contains("LEGACY_INVITATION_OWNER");

    assert!(!invitations_table_exists().await?);
    assert_eq!(wishes_now().await?, before);

    Ok(())
}

#[laravel::test(app = naming_the_owner)]
async fn the_named_account_owns_the_invitation(app: Application) -> laravel::Result<()> {
    the_site_as_it_was(&["owies@example.com", OWNER, "guest@example.com"], true).await?;

    app.command("migrate").await.assert_successful();

    let owner = db::query!("SELECT user_id FROM invitations").scalar::<i64>().await?;
    assert_eq!(owner, Some(2));

    Ok(())
}

#[laravel::test(app = naming_nobody_who_exists)]
async fn naming_an_account_that_does_not_exist_changes_nothing(app: Application) -> laravel::Result<()> {
    let before = the_site_as_it_was(&[OWNER], true).await?;

    app.command("migrate")
        .await
        .assert_failed()
        .assert_error_output_contains("someone@example.com");

    assert!(!invitations_table_exists().await?);
    assert_eq!(wishes_now().await?, before);

    Ok(())
}

#[laravel::test(app = before_invitations)]
async fn wishes_with_no_account_to_own_them_change_nothing(app: Application) -> laravel::Result<()> {
    let before = the_site_as_it_was(&[], true).await?;

    app.command("migrate")
        .await
        .assert_failed()
        .assert_error_output_contains("account:create");

    assert!(!invitations_table_exists().await?);
    assert_eq!(wishes_now().await?, before);

    Ok(())
}

#[laravel::test(app = before_invitations)]
async fn an_empty_site_gets_no_invitation(app: Application) -> laravel::Result<()> {
    the_site_as_it_was(&[], false).await?;

    app.command("migrate").await.assert_successful();

    let invitations = db::query!("SELECT COUNT(*) FROM invitations").scalar::<i64>().await?;
    assert_eq!(invitations, Some(0));

    Ok(())
}

#[laravel::test(app = before_invitations)]
async fn every_wish_must_belong_to_an_invitation_that_exists(app: Application) -> laravel::Result<()> {
    the_site_as_it_was(&[OWNER], true).await?;
    app.command("migrate").await.assert_successful();

    let without_one = db::query!("INSERT INTO wishes (name, message) VALUES ('Nobody', 'Hello')")
        .statement()
        .await;
    assert!(without_one.is_err(), "a wish without an invitation was stored");

    let with_a_missing_one =
        db::query!("INSERT INTO wishes (invitation_id, name, message) VALUES (99, 'Nobody', 'Hello')")
            .statement()
            .await;
    assert!(
        with_a_missing_one.is_err(),
        "a wish of an invitation that doesn't exist was stored"
    );

    let deleting = db::query!("DELETE FROM invitations").statement().await;
    assert!(deleting.is_err(), "an invitation with wishes was deleted");

    let index =
        db::query!("SELECT name FROM sqlite_master WHERE type = 'index' AND name = 'wishes_invitation_id_index'")
            .scalar::<String>()
            .await?;
    assert!(index.is_some(), "the wishes lost their invitation index");
    let status_index =
        db::query!("SELECT name FROM sqlite_master WHERE type = 'index' AND name = 'wishes_status_index'")
            .scalar::<String>()
            .await?;
    assert!(status_index.is_some(), "the wishes lost their status index");

    Ok(())
}

#[laravel::test(app = naming_the_owner)]
async fn the_accounts_that_existed_become_verified_customers(app: Application) -> laravel::Result<()> {
    the_site_as_it_was(&["someone@example.com", OWNER], true).await?;

    app.command("migrate").await.assert_successful();

    let accounts = db::query!("SELECT role, email_verified_at IS NOT NULL FROM users ORDER BY id")
        .select_as::<(String, bool)>()
        .await?;
    assert_eq!(
        accounts,
        [("customer".to_string(), true), ("customer".to_string(), true)]
    );

    Ok(())
}

#[laravel::test(app = before_invitations)]
async fn the_documented_recovery_from_a_missing_account_works(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    storage::put("wishes/khalid.jpg", "a photo").await?;
    storage::put("wishes/sara.webm", "a voice note").await?;
    let before = the_site_as_it_was(&[], true).await?;

    app.command("migrate")
        .await
        .assert_failed()
        .assert_error_output_contains("account:create");

    app.command("account:create --name=Israa --email=israa@example.com --password=long-enough-secret")
        .await
        .assert_successful();

    app.command("migrate").await.assert_successful();

    let (owner, role) = db::query!(
        "SELECT invitations.user_id, users.role FROM invitations JOIN users ON users.id = invitations.user_id"
    )
    .select_one_as::<(i64, String)>()
    .await?
    .expect("the invitation was created");
    let account = db::query!("SELECT id FROM users WHERE email = 'israa@example.com'")
        .scalar::<i64>()
        .await?;
    assert_eq!(Some(owner), account);
    assert_eq!(role, "customer");
    assert_eq!(wishes_now().await?, before);
    disk.assert_exists("wishes/khalid.jpg").await;
    disk.assert_exists("wishes/sara.webm").await;

    Ok(())
}

#[laravel::test(app = before_invitations)]
async fn an_account_holds_no_role_but_the_two_there_are(app: Application) -> laravel::Result<()> {
    the_site_as_it_was(&[OWNER], false).await?;
    app.command("migrate").await.assert_successful();

    let refused = db::query!("UPDATE users SET role = 'owner'").statement().await;
    assert!(refused.is_err(), "a role outside customer and admin was stored");

    Ok(())
}

#[laravel::test(app = before_invitations)]
async fn an_administrator_never_owns_the_wedding(app: Application) -> laravel::Result<()> {
    let before = the_site_as_it_was(&[], true).await?;
    app.command("migrate").await.assert_failed();

    app.command("admin:create --name=Ops --email=ops@example.com --password=long-enough-secret")
        .await
        .assert_successful();

    app.command("migrate")
        .await
        .assert_failed()
        .assert_error_output_contains("no customer account");
    assert!(!invitations_table_exists().await?);
    assert_eq!(wishes_now().await?, before);

    Ok(())
}

#[laravel::test(app = naming_the_owner)]
async fn naming_an_administrator_as_the_owner_changes_nothing(app: Application) -> laravel::Result<()> {
    let before = the_site_as_it_was(&[], true).await?;
    app.command("migrate").await.assert_failed();

    app.command(&format!(
        "admin:create --name=Ops --email={OWNER} --password=long-enough-secret"
    ))
    .await
    .assert_successful();
    app.command("account:create --name=Couple --email=couple@example.com --password=long-enough-secret")
        .await
        .assert_successful();

    app.command("migrate")
        .await
        .assert_failed()
        .assert_error_output_contains("no customer account has that email address");
    assert!(!invitations_table_exists().await?);
    assert_eq!(wishes_now().await?, before);

    Ok(())
}
