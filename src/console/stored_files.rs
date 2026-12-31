use laravel::config::filesystems::{Filesystems, LocalDisk};
use laravel::console::{Console, command};
use laravel::db;
use laravel::storage::{self, Disk, NotFound};
use laravel::stream::TryStreamExt;
use laravel::time::civil::Date;

use super::packages::size;
use crate::models::{Invitation, Wish};
use crate::support::backups;
use crate::support::orphans::{self, QUARANTINE, QUARANTINE_DAYS, Quarantine, SETTLE_DAYS, Survey};
use crate::support::retention::{self, Expiry};

/// Copy files the bucket doesn't have yet into it: those on the server's private disk from before the move to the
/// bucket, or, with `--from`, a folder such as one restored from a backup. Files already there are left alone, so
/// it can be run again; the source's files stay where they are.
#[command("storage:upload")]
pub async fn upload(
    /// A folder to upload instead of the server's private disk.
    #[arg(long)]
    from: Option<String>,
    console: &mut Console,
) -> laravel::Result<()> {
    let source = match from {
        Some(folder) => storage::build(LocalDisk::new(folder))?,
        None => storage::disk("local")?,
    };
    let copied = copy_missing(&source, &storage::disk("s3")?).await?;
    console.info(format!(
        "Copied {} of {} files to the bucket; the rest were already there.",
        copied.0, copied.1
    ));

    Ok(())
}

/// Make a folder a copy of the bucket, for backups: files the folder lacks are downloaded, and files the bucket no
/// longer has are removed, so a deleted guest's files leave the copy too.
#[command("storage:download")]
pub async fn download(
    /// The folder that holds the copy.
    folder: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let Ok(bucket) = storage::disk("s3") else {
        console.info("No bucket is configured; the files are on the server.");
        return Ok(());
    };
    let copy = storage::build(LocalDisk::new(folder))?;
    let copied = copy_missing(&bucket, &copy).await?;

    let kept: Vec<String> = bucket.all_files("").try_collect().await?;
    let held: Vec<String> = copy.all_files("").try_collect().await?;
    let mut removed = 0;
    for path in held.iter().filter(|path| !kept.contains(path)) {
        copy.delete(path).await?;
        removed += 1;
    }

    console.info(format!(
        "Copied {} of {} files from the bucket, and removed {removed} the bucket no longer has.",
        copied.0, copied.1
    ));

    Ok(())
}

/// How many files were copied, of how many `from` holds. A file that goes while this runs is skipped; any other
/// failure is logged and the rest are still copied, and the run fails at the end.
async fn copy_missing(from: &Disk, to: &Disk) -> laravel::Result<(usize, usize)> {
    let paths: Vec<String> = from.all_files("").try_collect().await?;
    let paths: Vec<&String> = paths
        .iter()
        .filter(|path| !path.split('/').any(|part| part.starts_with('.')))
        .collect();

    let (mut copied, mut failed) = (0, 0);
    for path in &paths {
        let copy = async {
            let missing = to.missing(path).await?;
            if missing {
                Box::pin(from.copy_to_disk(to, path)).await?;
            }
            Ok::<bool, laravel::Error>(missing)
        };
        match Box::pin(copy).await {
            Ok(true) => copied += 1,
            Ok(false) => {}
            Err(error) if error.is::<NotFound>() => {}
            Err(error) => {
                tracing::warn!("`{path}` could not be copied ({error}).");
                failed += 1;
            }
        }
    }

    if failed > 0 {
        return Err(laravel::Error::msg(format!(
            "{failed} of {} files could not be copied; see the log.",
            paths.len()
        )));
    }

    Ok((copied, paths.len()))
}

/// Record the size of every stored file whose row has none yet: guests' attachments, wherever their rows point (the
/// first wedding's early ones at `wishes/` included), and the couple's photos. Only sizes are written, never
/// `updated_at`, so it can be run again; rows whose file is missing are listed, not changed. It fails when the disk holds
/// none of the files, as when it reads the wrong one: every row looked for is missing and no row has a size yet.
#[command("storage:measure")]
pub async fn measure(
    /// Read every row's size again, not only the empty ones, as after a rollback during which files were replaced.
    #[arg(long)]
    all: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let disk = laravel::config().section::<Filesystems>().default.clone();
    console.info(format!("Reading sizes from the `{disk}` disk."));
    let mut sizes = Sizes::default();

    let wishes = Wish::query()
        .filter(Wish::media_path.is_not_null())
        .filter((!all).then(|| Wish::media_bytes.is_null()))
        .order_by(Wish::id.asc())
        .get()
        .await?;
    let mut attachments = 0;
    for wish in &wishes {
        let (id, Some(path)) = (wish.id, wish.media_path.as_deref()) else {
            continue;
        };
        let Some(bytes) = sizes.read(path, || format!("wish {id}")).await? else {
            continue;
        };
        // Guarded by the path, so an attachment replaced meanwhile keeps the size written with it...
        attachments += db::query!(
            "UPDATE wishes SET media_bytes = {bytes}
             WHERE id = {id} AND media_path = {path} AND ({all} OR media_bytes IS NULL)"
        )
        .update()
        .await?;
    }

    let invitations = Invitation::query()
        .filter(Invitation::photo.is_not_null())
        .filter((!all).then(|| Invitation::photo_bytes.is_null()))
        .order_by(Invitation::id.asc())
        .get()
        .await?;
    let mut photos = 0;
    for invitation in &invitations {
        let (id, Some(path)) = (invitation.id, invitation.photo.as_deref()) else {
            continue;
        };
        let Some(bytes) = sizes.read(path, || format!("invitation `{}`", invitation.slug)).await? else {
            continue;
        };
        photos += db::query!(
            "UPDATE invitations SET photo_bytes = {bytes}
             WHERE id = {id} AND photo = {path} AND ({all} OR photo_bytes IS NULL)"
        )
        .update()
        .await?;
    }

    console.info(format!("Measured {attachments} attachments and {photos} photos."));
    let looked_for = wishes.len() + invitations.len();
    let missing = sizes.missing.len();
    if missing > 0 {
        console.warn(format!("{missing} files are missing; their rows are left as they are:"));
        console.table(["Row", "File"], sizes.missing);
    }
    // A row measured before shows the disk holds the files, so the rest are only missing; `--all` looks at every row.
    if looked_for > 0 && missing == looked_for && (all || nothing_measured().await?) {
        return Err(laravel::Error::msg(format!(
            "None of the {looked_for} files is on the `{disk}` disk, and no file has been measured there; check that FILESYSTEM_DISK names the disk that holds them."
        )));
    }
    if sizes.failed > 0 {
        return Err(laravel::Error::msg(format!(
            "{} sizes could not be read; see the log, and run it again to measure them.",
            sizes.failed
        )));
    }

    Ok(())
}

/// Whether no row has a size recorded, so no file has ever been found on this disk.
async fn nothing_measured() -> laravel::Result<bool> {
    let measured = db::query!(
        "SELECT (SELECT COUNT(*) FROM wishes WHERE media_bytes IS NOT NULL)
              + (SELECT COUNT(*) FROM invitations WHERE photo_bytes IS NOT NULL)"
    )
    .scalar::<i64>()
    .await?;

    Ok(measured.unwrap_or(0) == 0)
}

/// What `storage:measure` couldn't read: the rows whose file is missing, and how many failed otherwise.
#[derive(Default)]
struct Sizes {
    missing: Vec<[String; 2]>,
    failed: usize,
}

impl Sizes {
    /// The file's size, or none when it is missing or can't be read, noted against the row `row` names.
    async fn read(&mut self, path: &str, row: impl FnOnce() -> String) -> laravel::Result<Option<i64>> {
        match storage::size(path).await {
            Ok(bytes) => Ok(Some(i64::try_from(bytes)?)),
            Err(error) if error.is::<NotFound>() => {
                self.missing.push([row(), path.to_string()]);
                Ok(None)
            }
            Err(error) => {
                tracing::warn!("The size of `{path}` could not be read ({error}).");
                self.failed += 1;
                Ok(None)
            }
        }
    }
}

/// List the files in invitations' own folders that nothing points to, and with `--move` move them into a dated
/// quarantine, deleting quarantines older than 30 days. Only `invitations/{id}/` and `share-cards/{id}/` are looked at;
/// files changed in the last 7 days, and every file of a kept or complimentary invitation, stay where they are.
#[command("storage:prune")]
pub async fn prune(
    /// Move the files listed into `pruned/{today}/`, and delete quarantines older than 30 days.
    #[arg(long = "move")]
    quarantine: bool,
    /// Move them even when they are more than a quarter of the files looked at. Never from the schedule.
    #[arg(long)]
    force: bool,
    /// Move nothing unless `BACKUP_PATH` holds a backup from the last 26 hours. The schedule always passes it.
    #[arg(long)]
    require_backup: bool,
    /// Move the quarantine of this date, such as 2027-01-31, back where its files were.
    #[arg(long, value_name = "DATE", conflicts_with_all = ["quarantine", "force", "require_backup"])]
    restore: Option<Date>,
    console: &mut Console,
) -> laravel::Result<()> {
    if let Some(date) = restore {
        let quarantine = Quarantine::of(date).await?;
        let restored = quarantine.restore().await?;
        console.info(format!(
            "Moved {} files back from `{}/`.",
            restored.files,
            quarantine.folder()
        ));
        if !restored.taken.is_empty() {
            console.warn(format!(
                "{} files stay in the quarantine, since a file has taken their place:",
                restored.taken.len()
            ));
            console.table(["File"], restored.taken.into_iter().map(|path| [path]));
        }
        if !restored.gone.is_empty() {
            console.warn(format!(
                "{} files stay in the quarantine, since their invitation no longer exists:",
                restored.gone.len()
            ));
            console.table(["File"], restored.gone.into_iter().map(|path| [path]));
        }
        if restored.failed > 0 {
            return Err(laravel::Error::msg(format!(
                "{} files could not be moved back; see the log, and run it again for them.",
                restored.failed
            )));
        }

        return Ok(());
    }

    let (disk, _) = orphans::disk()?;
    console.info(format!("Looking at invitations' own folders on the `{disk}` disk."));
    let survey = Survey::take().await?;

    if !survey.protected.is_empty() {
        console.info("Never moved:");
        console.table(
            ["Invitation", "Why", "Files"],
            survey.protected.iter().map(|protected| {
                [
                    protected.slug.clone(),
                    protected.why.clone(),
                    protected.files.to_string(),
                ]
            }),
        );
    }
    console.info(format!(
        "{} of the {} files looked at have nothing pointing to them, {} in all.",
        survey.orphans.len(),
        survey.looked_at,
        size(survey.bytes())
    ));
    if !survey.orphans.is_empty() {
        console.table(
            ["File", "Size", "Why"],
            survey
                .orphans
                .iter()
                .map(|orphan| [orphan.path.clone(), size(orphan.bytes), orphan.why.to_string()]),
        );
    }
    if !survey.unsettled.is_empty() {
        console.info(format!(
            "{} more are kept, changed in the last {SETTLE_DAYS} days or of a time that can't be read.",
            survey.unsettled.len()
        ));
    }
    if !survey.expired.is_empty() {
        console.info(format!(
            "Quarantines older than {QUARANTINE_DAYS} days, deleted with --move:"
        ));
        console.table(["Folder"], survey.expired.iter().map(|folder| [folder.clone()]));
    }

    if !quarantine {
        if let Some(refusal) = survey.refusal(force) {
            return Err(laravel::Error::msg(refusal));
        }
        console.info("Nothing was moved; run it with --move to quarantine them.");

        return Ok(());
    }
    if require_backup && let Some(missing) = backups::missing() {
        return Err(laravel::Error::msg(format!("{missing}\nNothing was moved.")));
    }

    let moved = survey.quarantine(force).await?;
    console.info(format!(
        "Quarantined {} files in `{QUARANTINE}/{}/`; {} had changed or come into use since the listing.",
        moved.files,
        laravel::time::today(),
        moved.kept,
    ));
    let purged = survey.purge(force).await;
    if let Ok(deleted) = purged {
        console.info(format!("Deleted {deleted} quarantines."));
    }
    if moved.failed > 0 {
        return Err(laravel::Error::msg(format!(
            "{} files could not be quarantined; see the log.",
            moved.failed
        )));
    }
    purged?;

    Ok(())
}

/// Email the couple of each invitation whose period ended 76 days ago that its guests' attachments will be removed,
/// and remove those of invitations whose notice was delivered at least 14 days before and whose period ended 90 days
/// ago. Names and messages, the couple's photo and the share card stay; kept and complimentary invitations are never
/// touched. While `STORAGE_EXPIRE` is off or the mailer is `log`, it only lists what it would do.
#[command("storage:expire")]
pub async fn expire(console: &mut Console) -> laravel::Result<()> {
    let expiry = Expiry::take().await?;

    if !expiry.protected.is_empty() {
        console.info("Never touched:");
        console.table(
            ["Invitation", "Why"],
            expiry
                .protected
                .iter()
                .map(|protected| [protected.slug.clone(), protected.why.to_string()]),
        );
    }
    console.info(format!(
        "{} invitations are due the notice that their guests' attachments will be removed.",
        expiry.notices.len()
    ));
    if !expiry.notices.is_empty() {
        console.table(
            ["Invitation", "Attachments", "Size", "Removed from"],
            expiry.notices.iter().map(|due| {
                [
                    due.invitation.slug.clone(),
                    due.attachments.to_string(),
                    size(due.bytes),
                    retention::removal_from(&due.invitation)
                        .map_or(String::new(), |from| from.strftime("%Y-%m-%d").to_string()),
                ]
            }),
        );
    }
    if !expiry.unconfirmed.is_empty() {
        console.info(format!(
            "{} invitations are due the notice, waiting for a confirmed email: their owner's address isn't confirmed, so nothing is sent or removed until it is.",
            expiry.unconfirmed.len()
        ));
        console.table(
            ["Invitation", "Attachments", "Size"],
            expiry.unconfirmed.iter().map(|due| {
                [
                    due.invitation.slug.clone(),
                    due.attachments.to_string(),
                    size(due.bytes),
                ]
            }),
        );
    }
    console.info(format!(
        "{} invitations are due the removal of their guests' attachments.",
        expiry.removals.len()
    ));
    if !expiry.removals.is_empty() {
        console.table(
            ["Invitation", "Notice sent", "Attachments", "Size"],
            expiry.removals.iter().map(|due| {
                [
                    due.invitation.slug.clone(),
                    due.invitation
                        .files_notice_sent_at
                        .map_or(String::new(), |sent| sent.strftime("%Y-%m-%d").to_string()),
                    due.attachments.to_string(),
                    size(due.bytes),
                ]
            }),
        );
    }

    if let Some(why) = retention::switched_off() {
        console.warn(format!("Nothing was sent or removed: {why}."));

        return Ok(());
    }

    let notified = expiry.notify().await;
    let removed = expiry.remove().await?;
    console.info(format!(
        "Sent {} notices. Removed {} attachments of {} invitations, {} in all.",
        notified.sent,
        removed.attachments,
        removed.invitations,
        size(removed.bytes)
    ));
    if notified.stale > 0 {
        console.warn(format!(
            "{} notices count for nothing: the notice was already sent or the period changed meanwhile.",
            notified.stale
        ));
    }
    if notified.unconfirmed > 0 {
        console.warn(format!(
            "{} notices were not sent, waiting for a confirmed email.",
            notified.unconfirmed
        ));
    }
    if notified.failed > 0 || removed.failed > 0 {
        return Err(laravel::Error::msg(format!(
            "{} notices could not be sent and {} files could not be deleted; see the log.",
            notified.failed, removed.failed
        )));
    }

    Ok(())
}
