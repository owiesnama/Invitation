use laravel::config::filesystems::{Filesystems, LocalDisk};
use laravel::config::{self, Env};

/// The framework's disks, with the private disk's folder movable: tests keep their files apart from the ones a
/// developer's own invitations have.
#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);
    let root = env
        .get::<String>("FILESYSTEM_LOCAL_ROOT")
        .unwrap_or_else(|| "storage/app/private".into());

    filesystems.add_disk("local", LocalDisk::new(root).mount("/storage/private/local"));

    filesystems
}
