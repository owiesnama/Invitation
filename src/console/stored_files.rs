use laravel::console::{Console, command};
use laravel::storage::{self, Disk};
use laravel::stream::TryStreamExt;

/// Copy every file on the server's private disk that the bucket doesn't have yet: guests' attachments, photos and
/// share cards from before the move to the bucket. The server's copies stay, as a backup, until removed by hand.
#[command("storage:upload")]
pub async fn upload(console: &mut Console) -> laravel::Result<()> {
    let copied = copy_missing(&storage::disk("local")?, &storage::disk("s3")?).await?;
    console.info(format!(
        "Copied {} of {} files to the bucket; the rest were already there.",
        copied.0, copied.1
    ));

    Ok(())
}

/// Copy every file in the bucket that the server's private disk doesn't have, so a backup of that disk holds them.
#[command("storage:download")]
pub async fn download(console: &mut Console) -> laravel::Result<()> {
    let copied = copy_missing(&storage::disk("s3")?, &storage::disk("local")?).await?;
    console.info(format!(
        "Copied {} of {} files from the bucket; the rest were already here.",
        copied.0, copied.1
    ));

    Ok(())
}

/// How many files were copied, of how many `from` holds.
async fn copy_missing(from: &Disk, to: &Disk) -> laravel::Result<(usize, usize)> {
    let paths: Vec<String> = from.all_files("").try_collect().await?;
    let mut copied = 0;
    for path in &paths {
        if to.missing(path).await? {
            from.copy_to_disk(to, path).await?;
            copied += 1;
        }
    }

    Ok((copied, paths.len()))
}
