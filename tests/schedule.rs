use std::time::{Duration, SystemTime};

use app::models::{Invitation, MediaKind, Wish};
use app::support::orphans;
use app::testing::Logged;
use laravel::storage::{self, FakeDisk};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

fn pruning() -> Application {
    app::testing::configure().with_env("STORAGE_PRUNE", "true").create()
}

fn expiring() -> Application {
    app::testing::configure().with_env("STORAGE_EXPIRE", "true").create()
}

fn both() -> Application {
    app::testing::configure()
        .with_envs([("STORAGE_PRUNE", "true"), ("STORAGE_EXPIRE", "true")])
        .create()
}

/// The scheduled tasks as `schedule:list` shows them: each one's cron expression and command line.
async fn scheduled(app: &Application) -> Vec<(String, String)> {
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
    let today = laravel::now().in_tz("UTC").expect("UTC is a time zone").date();
    today
        .tomorrow()
        .expect("a tomorrow")
        .at(hour, minute, 0, 0)
        .in_tz("UTC")
        .expect("UTC is a time zone")
        .timestamp()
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

#[laravel::test]
async fn nothing_is_scheduled_while_both_settings_are_off(app: Application) -> laravel::Result<()> {
    assert!(scheduled(&app).await.is_empty());

    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    in_use(&disk, &invitation).await?;
    let unused = orphan(&disk, invitation.id).await?;

    app.travel_to(tomorrow_at(1, 0));
    app.command("schedule:run")
        .await
        .assert_successful()
        .assert_error_output_contains("No scheduled tasks are due.");
    disk.assert_exists(&unused).await;

    Ok(())
}

#[laravel::test(app = pruning)]
async fn prune_moves_daily_at_four_in_riyadh_one_run_at_a_time(app: Application) -> laravel::Result<()> {
    assert_eq!(
        scheduled(&app).await,
        [("0 1 * * *".to_owned(), "app storage:prune '--move'".to_owned())]
    );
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
            ("0 1 * * *".to_owned(), "app storage:prune '--move'".to_owned()),
            ("30 1 * * *".to_owned(), "app storage:expire".to_owned()),
        ]
    );
    assert!(tasks.iter().all(|(_, command)| !command.contains("--force")));

    Ok(())
}

#[laravel::test(app = pruning)]
async fn the_scheduled_prune_quarantines_orphans(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    in_use(&disk, &invitation).await?;
    let unused = orphan(&disk, invitation.id).await?;

    app.travel_to(tomorrow_at(1, 0));
    app.command("schedule:run")
        .await
        .assert_successful()
        .assert_error_output_contains("storage:prune --move");
    disk.assert_missing(&unused).await;
    disk.assert_exists(&format!("{}/{}/{unused}", orphans::QUARANTINE, laravel::time::today()))
        .await;

    Ok(())
}

#[laravel::test(app = pruning)]
async fn a_refused_scheduled_prune_is_reported_as_an_error(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    let unused = orphan(&disk, invitation.id).await?;
    let logged = Logged::default();
    let _logging = tracing::subscriber::set_default(logged.clone());

    app.travel_to(tomorrow_at(1, 0));
    app.command("schedule:run")
        .await
        .assert_failed()
        .assert_error_output_contains("storage:prune --move failed");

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
