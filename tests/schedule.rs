use std::time::{Duration, SystemTime};

use app::models::{Invitation, MediaKind, Wish};
use app::support::orphans;
use app::testing::Logged;
use laravel::storage::{self, FakeDisk};
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan};

/// Where each test's backups are, so tests running at once never share one.
fn backups(test: &str) -> String {
    let path = format!("storage/app/testing/backups/{test}");
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).expect("the backups folder is made");

    path
}

fn pruning(test: &str) -> Application {
    app::testing::configure()
        .with_envs([("STORAGE_PRUNE", "true"), ("BACKUP_PATH", &backups(test))])
        .create()
}

fn pruning_listed() -> Application {
    pruning("listed")
}

fn pruning_a_refused_run() -> Application {
    pruning("refused")
}

fn pruning_after_a_backup() -> Application {
    pruning("after-a-backup")
}

fn pruning_without_a_recent_backup() -> Application {
    pruning("without-a-recent-backup")
}

fn pruning_the_bucket() -> Application {
    app::testing::configure()
        .with_envs([
            ("STORAGE_PRUNE", "true"),
            ("BACKUP_PATH", &backups("the-bucket")),
            ("FILESYSTEM_DISK", "s3"),
        ])
        .create()
}

fn pruning_with_nowhere_for_backups() -> Application {
    app::testing::configure().with_env("STORAGE_PRUNE", "true").create()
}

fn expiring() -> Application {
    app::testing::configure().with_env("STORAGE_EXPIRE", "true").create()
}

fn both() -> Application {
    app::testing::configure()
        .with_envs([
            ("STORAGE_PRUNE", "true"),
            ("STORAGE_EXPIRE", "true"),
            ("BACKUP_PATH", &backups("both")),
        ])
        .create()
}

const PRUNE: &str = "app storage:prune '--move' '--require-backup'";

const FLUSH: &str = "app queue:flush '--hours=168'";

/// The storage tasks as `schedule:list` shows them: each one's cron expression and command line.
async fn scheduled(app: &Application) -> Vec<(String, String)> {
    every_task(app)
        .await
        .into_iter()
        .filter(|(_, command)| command != FLUSH)
        .collect()
}

/// Every scheduled task, as `schedule:list` shows it.
async fn every_task(app: &Application) -> Vec<(String, String)> {
    let listing = app.command("schedule:list --json").await;
    listing.assert_successful();
    let tasks: Vec<serde_json::Value> = serde_json::from_str(listing.output().trim()).expect("the listing is JSON");

    tasks
        .iter()
        .map(|task| {
            (
                task["expression"].as_str().expect("an expression").to_owned(),
                task["command"].as_str().expect("a command").to_owned(),
            )
        })
        .collect()
}

/// Tests keep locks in memory, which `schedule:list` warns about only for tasks that take one.
const NO_SHARED_LOCKS: &str = "keeps its locks in one process, so `without_overlapping`";

/// Tomorrow at `hour:minute` UTC, the minute the scheduler reads a daily task's time in.
fn tomorrow_at(hour: i8, minute: i8) -> Timestamp {
    laravel::now()
        .in_tz("UTC")
        .expect("UTC is a time zone")
        .date()
        .tomorrow()
        .expect("a tomorrow")
        .at(hour, minute, 0, 0)
        .in_tz("UTC")
        .expect("UTC is a time zone")
        .timestamp()
}

/// A backup as `deploy/backup.sh` leaves it, taken at `taken`, holding `files`.
fn backed_up(test: &str, taken: Timestamp, files: &[&str]) {
    let name = taken
        .in_tz("UTC")
        .expect("UTC is a time zone")
        .strftime("%Y-%m-%dT%H%M%SZ")
        .to_string();
    let folder = format!("storage/app/testing/backups/{test}/{name}");
    std::fs::create_dir_all(&folder).expect("the backup's folder is made");
    for file in files {
        std::fs::write(format!("{folder}/{file}"), "a backup").expect("the backup's file is written");
    }
}

/// An orphaned attachment of `invitation`, last changed a month ago.
async fn orphan(disk: &FakeDisk, invitation_id: u64) -> laravel::Result<String> {
    let path = format!("invitations/{invitation_id}/wishes/unused.png");
    disk.put(&path, "an attachment no wish names").await?;
    let file = disk.path(&path)?.expect("a fake disk is local");
    std::fs::File::options()
        .write(true)
        .open(file)?
        .set_modified(SystemTime::now() - Duration::from_secs(30 * 24 * 60 * 60))?;

    Ok(path)
}

/// Enough attachments in use that one orphan is less than a quarter of the files.
async fn in_use(disk: &FakeDisk, invitation: &Invitation) -> laravel::Result<()> {
    for n in 0..4 {
        let path = format!("invitations/{}/wishes/in-use-{n}.png", invitation.id);
        disk.put(&path, "an attachment").await?;
        Wish::factory()
            .for_(Wish::invitation, invitation)
            .state(move |wish, _| wish.media_kind(Some(MediaKind::Photo)).media_path(Some(path.clone())))
            .create()
            .await?;
    }

    Ok(())
}

/// An invitation with files in use and one orphan, on the default disk.
async fn with_an_orphan(disk: &FakeDisk) -> laravel::Result<String> {
    let invitation = Invitation::factory().create().await?;
    in_use(disk, &invitation).await?;

    orphan(disk, invitation.id).await
}

#[laravel::test]
async fn no_storage_task_is_scheduled_while_both_settings_are_off(app: Application) -> laravel::Result<()> {
    assert!(scheduled(&app).await.is_empty());

    let disk = storage::fake("local")?;
    let unused = with_an_orphan(&disk).await?;

    app.travel_to(tomorrow_at(1, 0));
    app.command("schedule:run")
        .await
        .assert_successful()
        .assert_error_output_contains("No scheduled tasks are due.");
    disk.assert_exists(&unused).await;

    Ok(())
}

#[laravel::test]
async fn failed_emails_are_deleted_daily_a_week_after_failing_whatever_the_settings(
    app: Application,
) -> laravel::Result<()> {
    assert_eq!(every_task(&app).await, [("0 2 * * *".to_owned(), FLUSH.to_owned())]);

    Ok(())
}

#[laravel::test(app = both)]
async fn the_flush_comes_after_both_storage_tasks(app: Application) -> laravel::Result<()> {
    let tasks = every_task(&app).await;

    assert_eq!(tasks.len(), 3);
    assert_eq!(tasks[2], ("0 2 * * *".to_owned(), FLUSH.to_owned()));

    Ok(())
}

#[laravel::test(app = pruning_with_nowhere_for_backups)]
async fn prune_isnt_scheduled_without_a_backup_path(app: Application) -> laravel::Result<()> {
    assert!(scheduled(&app).await.is_empty());

    Ok(())
}

#[laravel::test(app = pruning_listed)]
async fn prune_moves_daily_at_four_in_riyadh_one_run_at_a_time(app: Application) -> laravel::Result<()> {
    assert_eq!(scheduled(&app).await, [("0 1 * * *".to_owned(), PRUNE.to_owned())]);
    app.command("schedule:list")
        .await
        .assert_error_output_contains(NO_SHARED_LOCKS);

    Ok(())
}

#[laravel::test(app = expiring)]
async fn expire_runs_daily_half_an_hour_later_one_run_at_a_time(app: Application) -> laravel::Result<()> {
    assert_eq!(
        scheduled(&app).await,
        [("30 1 * * *".to_owned(), "app storage:expire".to_owned())]
    );
    app.command("schedule:list")
        .await
        .assert_error_output_contains(NO_SHARED_LOCKS);

    Ok(())
}

#[laravel::test(app = both)]
async fn both_are_scheduled_apart_and_prune_is_never_forced(app: Application) -> laravel::Result<()> {
    let tasks = scheduled(&app).await;

    assert_eq!(
        tasks,
        [
            ("0 1 * * *".to_owned(), PRUNE.to_owned()),
            ("30 1 * * *".to_owned(), "app storage:expire".to_owned()),
        ]
    );
    assert!(tasks.iter().all(|(_, command)| !command.contains("--force")));

    Ok(())
}

#[laravel::test(app = pruning_after_a_backup)]
async fn the_scheduled_prune_quarantines_orphans_after_a_backup(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let unused = with_an_orphan(&disk).await?;
    let run = tomorrow_at(1, 0);
    backed_up("after-a-backup", run - 1.hours(), &["database.sqlite"]);

    app.travel_to(run);
    app.command("schedule:run")
        .await
        .assert_successful()
        .assert_error_output_contains("storage:prune --move --require-backup");
    disk.assert_missing(&unused).await;
    disk.assert_exists(&format!("{}/{}/{unused}", orphans::QUARANTINE, laravel::time::today()))
        .await;

    Ok(())
}

#[laravel::test(app = pruning_without_a_recent_backup)]
async fn the_scheduled_prune_moves_nothing_without_a_recent_backup(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let unused = with_an_orphan(&disk).await?;
    let run = tomorrow_at(1, 0);
    let test = "without-a-recent-backup";
    let logged = Logged::default();
    let _logging = tracing::subscriber::set_default(logged.clone());
    app.travel_to(run);

    for backup in [
        None,
        Some((run - 27.hours(), ["database.sqlite"].as_slice())),
        Some((run - 1.hours(), ["private.tar.gz"].as_slice())),
    ] {
        if let Some((taken, files)) = backup {
            backed_up(test, taken, files);
        }
        app.command("schedule:run")
            .await
            .assert_failed()
            .assert_error_output_contains("storage:prune --move --require-backup failed");
        disk.assert_exists(&unused).await;
    }

    let errors = logged.errors();
    let refusals = errors
        .iter()
        .filter(|error| error.contains("from the last 26 hours holds database.sqlite;"))
        .count();
    assert_eq!(refusals, 3, "{errors:?}");
    assert!(
        errors
            .iter()
            .any(|error| error.contains("the process exited with status 1")),
        "{errors:?}"
    );

    Ok(())
}

#[laravel::test(app = pruning_the_bucket)]
async fn a_backup_of_the_bucket_must_hold_its_files(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("s3")?;
    let unused = with_an_orphan(&disk).await?;
    let run = tomorrow_at(1, 0);
    backed_up("the-bucket", run - 2.hours(), &["database.sqlite"]);
    let logged = Logged::default();
    let _logging = tracing::subscriber::set_default(logged.clone());
    app.travel_to(run);

    app.command("schedule:run").await.assert_failed();
    disk.assert_exists(&unused).await;
    let errors = logged.errors();
    assert!(
        errors
            .iter()
            .any(|error| error.contains("holds database.sqlite and bucket.tar.gz")),
        "{errors:?}"
    );

    backed_up("the-bucket", run - 1.hours(), &["database.sqlite", "bucket.tar.gz"]);
    app.command("schedule:run").await.assert_successful();
    disk.assert_missing(&unused).await;

    Ok(())
}

#[laravel::test(app = pruning_a_refused_run)]
async fn a_refused_scheduled_prune_is_reported_as_an_error(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    let unused = orphan(&disk, invitation.id).await?;
    let run = tomorrow_at(1, 0);
    backed_up("refused", run - 1.hours(), &["database.sqlite"]);
    let logged = Logged::default();
    let _logging = tracing::subscriber::set_default(logged.clone());

    app.travel_to(run);
    app.command("schedule:run")
        .await
        .assert_failed()
        .assert_error_output_contains("storage:prune --move --require-backup failed");

    disk.assert_exists(&unused).await;
    let errors = logged.errors();
    assert!(
        errors.iter().any(|error| error.contains("no row names any file")),
        "{errors:?}"
    );
    assert!(
        errors
            .iter()
            .any(|error| error.contains("the process exited with status 1")),
        "{errors:?}"
    );

    Ok(())
}

#[laravel::test(app = expiring)]
async fn the_scheduled_expire_only_lists_with_the_log_mailer(app: Application) -> laravel::Result<()> {
    app.travel_to(tomorrow_at(1, 30));

    app.command("schedule:run")
        .await
        .assert_successful()
        .assert_error_output_contains("storage:expire");

    Ok(())
}

fn reading_email_events() -> Application {
    app::testing::configure()
        .with_envs([
            ("CLOUDFLARE_EMAIL_ACCOUNT_ID", "made-up-account"),
            ("CLOUDFLARE_EMAIL_API_TOKEN", "made-up-token"),
            ("CLOUDFLARE_EMAIL_EVENTS_QUEUE_ID", "made-up-queue"),
        ])
        .create()
}

fn email_events_without_a_queue() -> Application {
    app::testing::configure()
        .with_envs([
            ("CLOUDFLARE_EMAIL_ACCOUNT_ID", "made-up-account"),
            ("CLOUDFLARE_EMAIL_API_TOKEN", "made-up-token"),
        ])
        .create()
}

#[laravel::test(app = reading_email_events)]
async fn bounces_are_read_every_ten_minutes_one_run_at_a_time_with_the_queue_configured(
    app: Application,
) -> laravel::Result<()> {
    assert_eq!(
        scheduled(&app).await,
        [("*/10 * * * *".to_owned(), "app mail:bounces".to_owned())]
    );
    app.command("schedule:list")
        .await
        .assert_error_output_contains(NO_SHARED_LOCKS);

    Ok(())
}

#[laravel::test(app = email_events_without_a_queue)]
async fn bounces_arent_read_without_the_queue(app: Application) -> laravel::Result<()> {
    assert!(scheduled(&app).await.is_empty());

    Ok(())
}
