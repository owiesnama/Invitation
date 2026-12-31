//! How long a browser, or anything between, may keep a file this app serves.

use laravel::prelude::*;
use laravel::storage::FileResponse;

/// Never kept: what only the couple or the guest who sent it may see, which a moderation change must reach at once.
pub const NO_STORE: &str = "no-store";

/// Kept briefly by the guest's own browser alone, since the couple can still reject it.
pub const PRIVATE_BRIEFLY: &str = "private, max-age=300";

/// Kept for a year by anyone: a file whose URL names its version, so a new one has a new URL.
pub const IMMUTABLE: &str = "public, max-age=31536000, immutable";

#[laravel::query]
pub struct Version {
    pub v: Option<String>,
}

/// Kept for a few minutes by anyone: a file that is public but whose link names no version, or an older one.
pub const PUBLIC_BRIEFLY: &str = "public, max-age=300";

/// A file at the version its link asked for is kept for a year. A link naming an older version, or none, as an
/// app's cached preview or a link copied before may, still gets the current file, kept only briefly, so a year's
/// cache never holds anything but the version its URL names.
pub fn versioned(file: FileResponse, asked: Option<&str>, current: &str) -> Response {
    let cache = if asked == Some(current) {
        IMMUTABLE
    } else {
        PUBLIC_BRIEFLY
    };

    file.with_header("cache-control", cache)
}
