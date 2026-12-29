use laravel::config::filesystems::{Filesystems, LocalDisk, ReadThroughDisk};
use laravel::config::{self, Env};

/// The framework's disks, plus `media` for moving a site's files into the bucket (`s3`, an R2 bucket in production):
/// new files go to the bucket and files still only on the server are read from its disk, while `storage:upload`
/// copies them up. Once it has, the site uses `s3`, which serves byte ranges of videos straight from the bucket.
/// Nothing is copied up as it is read, so a read can't bring back a file a delete has just removed. The private
/// disk's folder can move, so tests keep their files apart from a developer's own invitations.
#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);
    let root = env
        .get::<String>("FILESYSTEM_LOCAL_ROOT")
        .unwrap_or_else(|| "storage/app/private".into());

    filesystems.add_disk("local", LocalDisk::new(root).mount("/storage/private/local"));
    filesystems.add_disk("media", ReadThroughDisk::new("s3", "local").without_promotion());

    filesystems
}
