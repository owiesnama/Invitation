use std::time::{Duration, SystemTime};

use app::models::{Entitlement, EntitlementSource, Invitation, MediaKind, Wish};
use app::support::orphans::{self, Quarantine, Survey};
use app::support::share_card::ShareCard;
use laravel::model::{create, update};
use laravel::storage::{self, FakeDisk};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

fn with_its_own_domain() -> Application {
    app::testing::configure()
        .with_env("INVITATION_DOMAINS", "owies-israa.test=owies-israa")
        .create()
}

fn with_a_home_invitation() -> Application {
    app::testing::configure()
        .with_env("PLATFORM_HOME_INVITATION", "sara-omar")
        .create()
}

fn on_the_bucket() -> Application {
    app::testing::configure().with_env("FILESYSTEM_DISK", "media").create()
}

/// Stores a file last changed `days` ago.
async fn stored(disk: &FakeDisk, path: &str, days: u64) -> laravel::Result<()> {
    disk.put(path, format!("the file at {path}")).await?;
    let file = disk.path(path)?.expect("a fake disk is local");
    std::fs::File::options()
        .write(true)
        .open(file)?
        .set_modified(SystemTime::now() - Duration::from_secs(days * 24 * 60 * 60))?;

    Ok(())
}

/// A wish whose attachment is at `path`, stored a month ago.
async fn attached(disk: &FakeDisk, invitation: &Invitation, path: String) -> laravel::Result<Wish> {
    stored(disk, &path, 30).await?;
    Wish::factory()
        .for_(Wish::invitation, invitation)
        .state(move |wish, _| wish.media_kind(Some(MediaKind::Photo)).media_path(Some(path.clone())))
        .create()
        .await
}

/// Enough files in use that a few orphans are less than a quarter of them.
async fn in_use(disk: &FakeDisk, invitation: &Invitation, count: usize) -> laravel::Result<()> {
    for n in 0..count {
        attached(
            disk,
            invitation,
            format!("invitations/{}/wishes/in-use-{n}.png", invitation.id),
        )
        .await?;
    }

    Ok(())
}

fn quarantined(path: &str) -> String {
    format!("{}/{}/{path}", orphans::QUARANTINE, laravel::time::today())
}

async fn complimentary(invitation: &Invitation) -> laravel::Result<()> {
    create!(Entitlement {
        invitation_id: invitation.id,
        package_id: None::<u64>,
        snapshot: r#"{"slug":"complimentary","name_ar":"مجانية","name_en":"Complimentary","price":0,"limits":{"themes":null,"looks":true,"music":true,"wish_media":["photo","audio","video"],"wishes":null,"rsvps":null,"storage_megabytes":null,"days":null}}"#,
        paid: 0_u64,
        paid_currency: app::support::money::Unit::Usd,
        source: EntitlementSource::Complimentary,
        note: "The wedding the platform began with",
        started_at: laravel::now().timestamp(),
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn each_kind_of_orphan_is_listed_then_quarantined(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let mut invitation = Invitation::factory().create().await?;
    let id = invitation.id;
    in_use(&disk, &invitation, 16).await?;
    let photo = format!("invitations/{id}/photo-new.jpg");
    stored(&disk, &photo, 30).await?;
    update!(invitation {
        photo: Some(photo.clone())
    })
    .await?;
    let card = ShareCard::current(&invitation).await?.path();
    stored(&disk, &card, 30).await?;
    let notes = format!("invitations/{id}/notes.txt");
    stored(&disk, &notes, 30).await?;

    let deleted = Invitation::factory().create().await?;
    Invitation::delete_rows(&[deleted.id]).await?;
    let orphans = [
        format!("invitations/{id}/wishes/unused.png"),
        format!("invitations/{id}/photo-old.jpg"),
        format!("share-cards/{id}/gold-0000000000000000.jpg"),
        format!("invitations/{}/wishes/theirs.png", deleted.id),
        format!("share-cards/{}/gold-0123.jpg", deleted.id),
    ];
    for orphan in &orphans {
        stored(&disk, orphan, 30).await?;
    }

    let listing = app.command("storage:prune").await;
    listing
        .assert_successful()
        .assert_error_output_contains("Looking at invitations' own folders on the `local` disk")
        .assert_error_output_contains("5 of the 24 files looked at have nothing pointing to them")
        .assert_error_output_contains("Nothing was moved")
        .assert_output_contains("no wish names it")
        .assert_output_contains("the invitation has another photo")
        .assert_output_contains("the invitation shows another card")
        .assert_output_contains("its invitation doesn't exist");
    for orphan in &orphans {
        listing.assert_output_contains(orphan);
        disk.assert_exists(orphan).await;
    }

    app.command("storage:prune --move")
        .await
        .assert_successful()
        .assert_error_output_contains("Quarantined 5 files");
    for orphan in &orphans {
        disk.assert_missing(orphan).await;
        disk.assert_contents(&quarantined(orphan), format!("the file at {orphan}"))
            .await;
    }
    for kept in [&photo, &card, &notes, &format!("invitations/{id}/wishes/in-use-0.png")] {
        disk.assert_exists(kept).await;
    }

    Ok(())
}

#[laravel::test]
async fn files_changed_in_the_last_week_stay(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    in_use(&disk, &invitation, 8).await?;
    let fresh = format!("invitations/{}/wishes/fresh.png", invitation.id);
    stored(&disk, &fresh, 6).await?;

    app.command("storage:prune --move")
        .await
        .assert_successful()
        .assert_error_output_contains("0 of the 9 files looked at")
        .assert_error_output_contains("1 more are kept, changed in the last 7 days")
        .assert_error_output_contains("Quarantined 0 files");
    disk.assert_exists(&fresh).await;

    Ok(())
}

#[laravel::test]
async fn a_file_whose_time_cant_be_read_is_never_old(_app: Application) -> laravel::Result<()> {
    assert!(!orphans::settled(None));
    assert!(!orphans::settled(Some(SystemTime::now())));
    assert!(orphans::settled(Some(
        SystemTime::now() - Duration::from_secs(8 * 24 * 60 * 60)
    )));

    Ok(())
}

#[laravel::test]
async fn the_first_weddings_wishes_folder_is_never_listed(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    in_use(&disk, &invitation, 4).await?;
    stored(&disk, "wishes/stray.png", 30).await?;
    Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_photo("wishes/legacy.png")
        .create()
        .await?;

    app.command("storage:prune --move")
        .await
        .assert_successful()
        .assert_error_output_contains("0 of the 4 files looked at")
        .assert_output_missing("wishes/stray.png");
    disk.assert_exists("wishes/stray.png").await;

    Ok(())
}

#[laravel::test(app = with_its_own_domain)]
async fn kept_and_complimentary_invitations_are_never_touched(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let kept = Invitation::factory()
        .state(|invitation, _| invitation.slug("owies-israa"))
        .create()
        .await?;
    let gift = Invitation::factory().create().await?;
    complimentary(&gift).await?;
    let other = Invitation::factory().create().await?;
    in_use(&disk, &other, 4).await?;
    let unused = [
        format!("invitations/{}/wishes/unused.png", kept.id),
        format!("invitations/{}/photo-old.jpg", kept.id),
        format!("share-cards/{}/old.jpg", kept.id),
        format!("invitations/{}/wishes/unused.png", gift.id),
    ];
    for path in &unused {
        stored(&disk, path, 30).await?;
    }

    let run = app.command("storage:prune --move").await;
    run.assert_successful()
        .assert_error_output_contains("Never moved")
        .assert_output_contains("owies-israa")
        .assert_output_contains("kept by the configuration")
        .assert_output_contains("complimentary")
        .assert_output_contains(&gift.slug)
        .assert_error_output_contains("0 of the 4 files looked at");
    for path in &unused {
        run.assert_output_missing(path);
        disk.assert_exists(path).await;
    }

    Ok(())
}

#[laravel::test]
async fn nothing_moves_on_an_empty_database(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    stored(&disk, "invitations/1/wishes/photo.png", 30).await?;

    app.command("storage:prune --move --force")
        .await
        .assert_failed()
        .assert_error_output_contains("The database has no invitations");
    disk.assert_exists("invitations/1/wishes/photo.png").await;

    Ok(())
}

#[laravel::test]
async fn nothing_moves_when_the_database_is_older_than_the_files(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    in_use(&disk, &invitation, 8).await?;
    let newer = format!("invitations/{}/wishes/photo.png", invitation.id + 1);
    stored(&disk, &newer, 30).await?;

    app.command("storage:prune --move --force")
        .await
        .assert_failed()
        .assert_error_output_contains(&format!(
            "`invitations/{}/` is above the highest invitation id the database has given, {}",
            invitation.id + 1,
            invitation.id
        ))
        .assert_error_output_contains("Nothing was moved");
    disk.assert_exists(&newer).await;

    // The folder of the last invitation made, since deleted, is only an orphan.
    let deleted = Invitation::factory().create().await?;
    Invitation::delete_rows(&[deleted.id]).await?;
    assert_eq!(deleted.id, invitation.id + 1);
    app.command("storage:prune --move")
        .await
        .assert_successful()
        .assert_error_output_contains("Quarantined 1 files");
    disk.assert_exists(&quarantined(&newer)).await;

    Ok(())
}

#[laravel::test]
async fn nothing_moves_when_a_named_file_is_missing_from_the_listing(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    in_use(&disk, &invitation, 8).await?;
    let unused = format!("invitations/{}/wishes/unused.png", invitation.id);
    stored(&disk, &unused, 30).await?;
    let lost = format!("invitations/{}/wishes/lost.png", invitation.id);
    attached(&disk, &invitation, lost.clone()).await?;
    disk.delete(&lost).await?;

    app.command("storage:prune --move --force")
        .await
        .assert_failed()
        .assert_error_output_contains(&format!(
            "1 files the database names are missing from the listing, such as `{lost}`"
        ));
    disk.assert_exists(&unused).await;

    Ok(())
}

#[laravel::test]
async fn more_than_a_quarter_moves_only_with_force(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    in_use(&disk, &invitation, 2).await?;
    let unused = format!("invitations/{}/wishes/unused.png", invitation.id);
    stored(&disk, &unused, 30).await?;

    for command in ["storage:prune", "storage:prune --move"] {
        app.command(command)
            .await
            .assert_failed()
            .assert_error_output_contains(
                "1 of the 3 files in existing invitations' folders would move, more than a quarter",
            )
            .assert_error_output_contains("Nothing was moved");
        disk.assert_exists(&unused).await;
    }

    app.command("storage:prune --move --force")
        .await
        .assert_successful()
        .assert_error_output_contains("Quarantined 1 files");
    disk.assert_exists(&quarantined(&unused)).await;

    Ok(())
}

#[laravel::test(app = on_the_bucket)]
async fn nothing_is_listed_or_moved_on_the_media_disk(app: Application) -> laravel::Result<()> {
    let server = storage::fake("local")?;
    let bucket = storage::fake("s3")?;
    Invitation::factory().create().await?;
    stored(&bucket, "invitations/1/wishes/unused.png", 30).await?;
    stored(&server, "invitations/1/wishes/old.png", 30).await?;

    for command in ["storage:prune --move --force", "storage:prune --restore=2027-01-01"] {
        app.command(command)
            .await
            .assert_failed()
            .assert_error_output_contains("The default disk is `media`");
    }
    bucket.assert_exists("invitations/1/wishes/unused.png").await;
    server.assert_exists("invitations/1/wishes/old.png").await;

    Ok(())
}

#[laravel::test]
async fn a_file_that_comes_into_use_after_the_listing_stays(_app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    in_use(&disk, &invitation, 12).await?;
    let attached_since = format!("invitations/{}/wishes/attached-since.png", invitation.id);
    let uploaded_again = format!("invitations/{}/wishes/uploaded-again.png", invitation.id);
    let unused = format!("invitations/{}/wishes/unused.png", invitation.id);
    for path in [&attached_since, &uploaded_again, &unused] {
        stored(&disk, path, 30).await?;
    }

    let survey = Survey::take().await?;
    assert_eq!(survey.orphans.len(), 3);
    assert!(survey.refusal(false).is_none());
    let path = attached_since.clone();
    Wish::factory()
        .for_(Wish::invitation, &invitation)
        .state(move |wish, _| wish.media_kind(Some(MediaKind::Photo)).media_path(Some(path.clone())))
        .create()
        .await?;
    disk.put(&uploaded_again, "a new upload").await?;

    let moved = survey.quarantine(false).await?;
    assert_eq!((moved.files, moved.kept, moved.failed), (1, 2, 0));
    disk.assert_exists(&attached_since).await;
    disk.assert_contents(&uploaded_again, "a new upload").await;
    disk.assert_exists(&quarantined(&unused)).await;

    Ok(())
}

#[laravel::test]
async fn a_quarantine_is_deleted_only_after_thirty_days(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    in_use(&disk, &invitation, 4).await?;
    let today = laravel::time::today();
    let old = format!("pruned/{}", today.checked_sub(31.days())?);
    let young = format!("pruned/{}", today.checked_sub(30.days())?);
    for folder in [&old, &young] {
        disk.put(&format!("{folder}/invitations/1/wishes/a.png"), "a photo")
            .await?;
    }
    disk.put("pruned/notes/a.txt", "not a quarantine").await?;

    app.command("storage:prune")
        .await
        .assert_successful()
        .assert_error_output_contains("Quarantines older than 30 days")
        .assert_output_contains(&old)
        .assert_output_missing(&young);
    disk.assert_exists(&format!("{old}/invitations/1/wishes/a.png")).await;

    app.command("storage:prune --move")
        .await
        .assert_successful()
        .assert_error_output_contains("Deleted 1 quarantines");
    disk.assert_missing(&format!("{old}/invitations/1/wishes/a.png")).await;
    disk.assert_exists(&format!("{young}/invitations/1/wishes/a.png")).await;
    disk.assert_exists("pruned/notes/a.txt").await;

    Ok(())
}

#[laravel::test]
async fn a_refused_run_deletes_no_quarantine(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let old = format!("pruned/{}", laravel::time::today().checked_sub(31.days())?);
    disk.put(&format!("{old}/invitations/1/wishes/a.png"), "a photo")
        .await?;

    app.command("storage:prune --move")
        .await
        .assert_failed()
        .assert_error_output_contains("The database has no invitations");
    disk.assert_exists(&format!("{old}/invitations/1/wishes/a.png")).await;

    Ok(())
}

#[laravel::test]
async fn a_quarantine_is_restored(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    in_use(&disk, &invitation, 8).await?;
    let needed = format!("invitations/{}/wishes/needed.png", invitation.id);
    let replaced = format!("invitations/{}/wishes/replaced.png", invitation.id);
    for path in [&needed, &replaced] {
        stored(&disk, path, 30).await?;
    }
    app.command("storage:prune --move")
        .await
        .assert_successful()
        .assert_error_output_contains("Quarantined 2 files");
    disk.put(&replaced, "a file that took its place").await?;

    let today = laravel::time::today();
    app.command(&format!("storage:prune --restore={today}"))
        .await
        .assert_successful()
        .assert_error_output_contains(&format!("Moved 1 files back from `pruned/{today}/`"))
        .assert_error_output_contains("1 files stay in the quarantine")
        .assert_output_contains(&replaced);
    disk.assert_contents(&needed, format!("the file at {needed}")).await;
    disk.assert_missing(&quarantined(&needed)).await;
    disk.assert_contents(&replaced, "a file that took its place").await;
    disk.assert_exists(&quarantined(&replaced)).await;

    disk.delete(&replaced).await?;
    app.command(&format!("storage:prune --restore={today}"))
        .await
        .assert_successful()
        .assert_error_output_contains("Moved 1 files back");
    disk.assert_contents(&replaced, format!("the file at {replaced}")).await;

    app.command(&format!("storage:prune --restore={today}"))
        .await
        .assert_failed()
        .assert_error_output_contains("There is no quarantine");
    app.command("storage:prune --restore=../invitations")
        .await
        .assert_failed();

    Ok(())
}

#[laravel::test]
async fn a_file_added_to_the_quarantine_after_the_restores_listing_stays(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    in_use(&disk, &invitation, 8).await?;
    let unused = format!("invitations/{}/wishes/unused.png", invitation.id);
    stored(&disk, &unused, 30).await?;
    app.command("storage:prune --move").await.assert_successful();

    let quarantine = Quarantine::of(laravel::time::today()).await?;
    let late = quarantined(&format!("invitations/{}/wishes/late.png", invitation.id));
    disk.put(&late, "moved in by another run").await?;
    let restored = quarantine.restore().await?;

    assert_eq!(restored.files, 1);
    disk.assert_exists(&unused).await;
    disk.assert_contents(&late, "moved in by another run").await;

    Ok(())
}

#[laravel::test]
async fn files_of_a_deleted_invitation_stay_in_the_quarantine(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    in_use(&disk, &invitation, 8).await?;
    let deleted = Invitation::factory().create().await?;
    let theirs = format!("invitations/{}/wishes/theirs.png", deleted.id);
    stored(&disk, &theirs, 30).await?;
    app.command("storage:prune --move").await.assert_successful();
    Invitation::delete_rows(&[deleted.id]).await?;

    app.command(&format!("storage:prune --restore={}", laravel::time::today()))
        .await
        .assert_successful()
        .assert_error_output_contains("Moved 0 files back")
        .assert_error_output_contains("1 files stay in the quarantine, since their invitation no longer exists")
        .assert_output_contains(&theirs);
    disk.assert_missing(&theirs).await;
    disk.assert_exists(&quarantined(&theirs)).await;

    Ok(())
}

/// Columns whose names say they hold a storage key, and the ones among them prune reads in `orphans::named_keys`.
/// A new one must be read there, or its files would be taken for orphans, and then added here.
#[laravel::test]
async fn prune_reads_every_column_that_holds_a_file(_app: Application) -> laravel::Result<()> {
    const READ_BY_PRUNE: [&str; 3] = ["invitations.draft_photo", "invitations.photo", "wishes.media_path"];
    let tables = laravel::db::query!(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name"
    )
    .select_as::<(String,)>()
    .await?;

    let mut holding_files = Vec::new();
    for (table,) in tables {
        let columns = laravel::db::query!("SELECT name FROM pragma_table_info({table})")
            .select_as::<(String,)>()
            .await?;
        for (column,) in columns {
            let name = column.to_ascii_lowercase();
            if [
                "path",
                "photo",
                "file",
                "media",
                "image",
                "picture",
                "attachment",
                "_key",
                "card",
            ]
            .iter()
            .any(|word| name.contains(word))
                && !name.ends_with("_bytes")
                && !name.ends_with("_at")
                && !name.ends_with("_kind")
                && !name.ends_with("_status")
                && !name.ends_with("_is_public")
                && !name.ends_with("_removed")
            {
                holding_files.push(format!("{table}.{column}"));
            }
        }
    }
    holding_files.sort();

    assert_eq!(
        holding_files, READ_BY_PRUNE,
        "a column that holds a storage key must be read by `orphans::named_keys`"
    );

    Ok(())
}

#[laravel::test(app = with_its_own_domain)]
async fn every_protected_invitation_is_listed_and_a_kept_one_must_exist(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let other = Invitation::factory().create().await?;
    in_use(&disk, &other, 4).await?;

    app.command("storage:prune --move --force")
        .await
        .assert_failed()
        .assert_error_output_contains("The configuration keeps `owies-israa`, but no invitation has that address")
        .assert_error_output_contains("Nothing was moved");

    Invitation::factory()
        .state(|invitation, _| invitation.slug("owies-israa"))
        .create()
        .await?;
    app.command("storage:prune")
        .await
        .assert_successful()
        .assert_output_contains("owies-israa")
        .assert_output_contains("kept by the configuration");

    Ok(())
}

#[laravel::test(app = with_a_home_invitation)]
async fn the_home_invitation_is_never_touched(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let home = Invitation::factory()
        .state(|invitation, _| invitation.slug("sara-omar"))
        .create()
        .await?;
    let other = Invitation::factory().create().await?;
    in_use(&disk, &other, 4).await?;
    let unused = format!("invitations/{}/wishes/unused.png", home.id);
    stored(&disk, &unused, 30).await?;

    app.command("storage:prune --move")
        .await
        .assert_successful()
        .assert_output_contains("sara-omar")
        .assert_output_missing(&unused);
    disk.assert_exists(&unused).await;

    Ok(())
}

#[laravel::test]
async fn an_ended_complimentary_package_still_protects(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let gift = Invitation::factory().create().await?;
    complimentary(&gift).await?;
    laravel::db::query!("UPDATE entitlements SET ended_at = CURRENT_TIMESTAMP, end_reason = 'cancelled'")
        .update()
        .await?;
    let other = Invitation::factory().create().await?;
    in_use(&disk, &other, 4).await?;
    let unused = format!("invitations/{}/wishes/unused.png", gift.id);
    stored(&disk, &unused, 30).await?;

    app.command("storage:prune --move")
        .await
        .assert_successful()
        .assert_output_contains(&gift.slug);
    disk.assert_exists(&unused).await;

    Ok(())
}

#[laravel::test]
async fn nothing_moves_when_no_row_names_a_file(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    let unused = format!("invitations/{}/wishes/photo.png", invitation.id);
    stored(&disk, &unused, 30).await?;
    // The first wedding's early attachments name no file in an invitation's folder.
    Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_photo("wishes/legacy.png")
        .create()
        .await?;

    app.command("storage:prune --move --force")
        .await
        .assert_failed()
        .assert_error_output_contains("Invitations' folders hold 1 files, but no row names any file in them");
    disk.assert_exists(&unused).await;

    Ok(())
}

#[laravel::test]
async fn nothing_moves_with_a_share_card_folder_above_the_highest_id(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    in_use(&disk, &invitation, 8).await?;
    let card = format!("share-cards/{}/gold-0123.jpg", invitation.id + 1);
    stored(&disk, &card, 30).await?;

    app.command("storage:prune --move --force")
        .await
        .assert_failed()
        .assert_error_output_contains(&format!(
            "`share-cards/{}/` is above the highest invitation id",
            invitation.id + 1
        ));
    disk.assert_exists(&card).await;

    Ok(())
}

#[laravel::test]
async fn a_deleted_accounts_folders_dont_count_toward_the_quarter(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    in_use(&disk, &invitation, 4).await?;
    let deleted = Invitation::factory().create().await?;
    for n in 0..10 {
        stored(&disk, &format!("invitations/{}/wishes/{n}.png", deleted.id), 30).await?;
    }
    Invitation::delete_rows(&[deleted.id]).await?;

    app.command("storage:prune --move")
        .await
        .assert_successful()
        .assert_error_output_contains("10 of the 14 files looked at")
        .assert_error_output_contains("Quarantined 10 files");

    Ok(())
}

#[laravel::test]
async fn exactly_a_quarter_moves(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    in_use(&disk, &invitation, 3).await?;
    let unused = format!("invitations/{}/wishes/unused.png", invitation.id);
    stored(&disk, &unused, 30).await?;

    app.command("storage:prune --move")
        .await
        .assert_successful()
        .assert_error_output_contains("Quarantined 1 files");
    disk.assert_missing(&unused).await;

    Ok(())
}

#[laravel::test]
async fn a_move_that_fails_fails_the_run(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    in_use(&disk, &invitation, 8).await?;
    let unused = format!("invitations/{}/wishes/unused.png", invitation.id);
    stored(&disk, &unused, 30).await?;
    // A file where the quarantine needs a folder.
    disk.put(
        &quarantined(&format!("invitations/{}/wishes", invitation.id)),
        "in the way",
    )
    .await?;

    app.command("storage:prune --move")
        .await
        .assert_failed()
        .assert_error_output_contains("Quarantined 0 files")
        .assert_error_output_contains("1 files could not be quarantined");
    disk.assert_exists(&unused).await;

    Ok(())
}

#[laravel::test]
async fn a_wish_deleted_during_the_listing_neither_refuses_nor_moves(_app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    in_use(&disk, &invitation, 8).await?;
    let path = format!("invitations/{}/wishes/deleted.png", invitation.id);
    let wish = attached(&disk, &invitation, path.clone()).await?;

    let survey = Survey::take_around(async || {
        laravel::db::query!("DELETE FROM wishes WHERE id = {wish.id}")
            .statement()
            .await?;
        storage::delete(&path).await
    })
    .await?;

    assert!(survey.refusal(false).is_none());
    assert!(survey.orphans.iter().all(|orphan| orphan.path != path));

    Ok(())
}
