use laravel::config::filesystems::{Filesystems, LocalDisk, ReadThroughDisk};
use laravel::config::{self, Env};

/// The framework's disks, plus `media`: the bucket (`s3`, an R2 bucket in production) with the local disk behind it.
/// With `FILESYSTEM_DISK=media` new files go to the bucket, files still only on the server are read from it and
/// copied up, and deletes reach both; `storage:upload` copies the rest. The private disk's folder can move, so
/// tests keep their files apart from a developer's own invitations.
#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);
    let root = env
        .get::<String>("FILESYSTEM_LOCAL_ROOT")
        .unwrap_or_else(|| "storage/app/private".into());

    filesystems.add_disk("local", LocalDisk::new(root).mount("/storage/private/local"));
    filesystems.add_disk("media", ReadThroughDisk::new("s3", "local"));

    filesystems
}
