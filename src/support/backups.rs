//! Whether `deploy/backup.sh` has left a recent backup in `BACKUP_PATH`, which the scheduled prune requires before it
//! moves anything.

use std::path::Path;

use laravel::config::filesystems::Filesystems;
use laravel::time::{ToSpan, civil};

use crate::config::services::Backups;

/// The backup job runs once a day; two hours more allow for a slow one.
pub const MAX_AGE_HOURS: i64 = 26;

/// Why there is no backup recent enough to move files after, or `None` when there is one: a folder named by its time
/// as `deploy/backup.sh` names it (`2027-01-31T000000Z`), at most 26 hours old, that holds the database and, with
/// the files in the bucket, the bucket's archive.
pub fn missing() -> Option<String> {
    let Some(path) = laravel::config().section::<Backups>().path.clone() else {
        return Some("BACKUP_PATH is not set, so there is no backup to check.".to_owned());
    };
    let needs_bucket = laravel::config().section::<Filesystems>().default == "s3";
    let since = laravel::now().timestamp() - MAX_AGE_HOURS.hours();

    let recent = std::fs::read_dir(&path)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .any(|entry| {
            let folder = entry.path();
            let taken = entry
                .file_name()
                .to_str()
                .and_then(|name| civil::DateTime::strptime("%Y-%m-%dT%H%M%SZ", name).ok())
                .and_then(|time| time.in_tz("UTC").ok());

            taken.is_some_and(|taken| taken.timestamp() >= since) && complete(&folder, needs_bucket)
        });

    (!recent).then(|| {
        format!(
            "No backup in `{path}` from the last {MAX_AGE_HOURS} hours holds database.sqlite{}; run deploy/backup.sh, \
             or check the scheduled job that runs it.",
            if needs_bucket { " and bucket.tar.gz" } else { "" }
        )
    })
}

fn complete(folder: &Path, needs_bucket: bool) -> bool {
    folder.join("database.sqlite").is_file() && (!needs_bucket || folder.join("bucket.tar.gz").is_file())
}
