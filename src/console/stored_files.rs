use laravel::config::filesystems::LocalDisk;
use laravel::console::{Console, command};
use laravel::storage::{self, Disk, NotFound};
use laravel::stream::TryStreamExt;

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
