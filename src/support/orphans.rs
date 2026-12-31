use std::collections::{HashMap, HashSet};
use std::fmt;
use std::time::SystemTime;

use laravel::config::filesystems::Filesystems;
use laravel::db;
use laravel::storage::{self, Disk, NotFound};
use laravel::stream::TryStreamExt;
use laravel::time::{Dates, Timestamp, ToSpan, civil::Date};

use crate::models::{Entitlement, EntitlementSource, Invitation, Wish};
use crate::support::hosts::Hosts;
use crate::support::share_card::ShareCard;

/// How long a file must have gone unchanged before it may move: an upload's row may still be on its way.
pub const SETTLE_DAYS: i64 = 7;
/// How long a quarantine is kept before a later run deletes it.
pub const QUARANTINE_DAYS: i64 = 30;
/// Where moved files wait, at `pruned/{date}/{original key}`.
pub const QUARANTINE: &str = "pruned";

/// The only folders looked at. Root `wishes/`, where the first wedding's early attachments are, is never listed.
const FOLDERS: [&str; 2] = ["invitations", "share-cards"];

/// Why nothing points to a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// Its folder's invitation doesn't exist.
    NoInvitation,
    /// No wish names it, as after a delete that failed (TD-2).
    UnusedAttachment,
    /// The invitation's photo is another one, as for the loser of two uploads at once (TD-5).
    ReplacedPhoto,
    /// The invitation's links show another card.
    OldShareCard,
}

impl fmt::Display for Why {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoInvitation => "its invitation doesn't exist",
            Self::UnusedAttachment => "no wish names it",
            Self::ReplacedPhoto => "the invitation has another photo",
            Self::OldShareCard => "the invitation shows another card",
        })
    }
}

/// A file nothing points to, old enough to move.
#[derive(Clone, Debug)]
pub struct Orphan {
    pub path: String,
    pub invitation_id: u64,
    pub why: Why,
    pub bytes: u64,
}

/// What stops a run from moving anything, whatever `--force` says.
#[derive(Clone, Debug)]
pub enum Refusal {
    NoInvitations,
    /// The database is older than the bucket, as after restoring an old backup.
    FolderAboveHighestId {
        folder: String,
        highest: u64,
    },
    /// Keys the database names that the listing lacks: it is incomplete or of the wrong bucket.
    MissingKeys(Vec<String>),
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoInvitations => write!(f, "The database has no invitations."),
            Self::FolderAboveHighestId { folder, highest } => write!(
                f,
                "`{folder}` is above the highest invitation id the database has given, {highest}: the database is older than the files."
            ),
            Self::MissingKeys(keys) => write!(
                f,
                "{} files the database names are missing from the listing, such as `{}`: the listing is incomplete or of another disk.",
                keys.len(),
                keys[0]
            ),
        }
    }
}

/// A listing of invitations' own folders against the database: what would move, what is kept and why, and
/// whether moving is safe. Taking one changes nothing.
#[derive(Debug)]
pub struct Survey {
    disk: Disk,
    /// Files listed outside the protected invitations' folders.
    pub looked_at: usize,
    pub orphans: Vec<Orphan>,
    /// Orphans kept because they changed within [`SETTLE_DAYS`] or their time can't be read.
    pub unsettled: Vec<String>,
    /// Invitations whose files are never moved, with how many files they hold, for a person to check.
    pub protected: Vec<(String, usize)>,
    pub refusals: Vec<Refusal>,
    /// Quarantines older than [`QUARANTINE_DAYS`].
    pub expired: Vec<String>,
}

/// The disk prune works on: the default one, unless that is `media`, whose listing mixes the server's disk with
/// the bucket.
pub fn disk() -> laravel::Result<(String, Disk)> {
    let name = laravel::config().section::<Filesystems>().default.clone();
    if name == "media" {
        return Err(laravel::Error::msg(
            "The default disk is `media`, whose listing mixes the server's disk with the bucket; run it on `s3`.",
        ));
    }

    Ok((name.clone(), storage::disk(&name)?))
}

impl Survey {
    pub async fn take() -> laravel::Result<Self> {
        let (_, disk) = disk()?;
        // Rows are read on both sides of the listing, so a row added or removed meanwhile neither moves its file
        // nor looks missing.
        let holdings = Holdings::load().await?;
        let mut listed = Vec::new();
        for folder in FOLDERS {
            let paths: Vec<String> = disk.all_files(folder).try_collect().await?;
            listed.extend(paths);
        }
        let named_after = named_keys().await?;

        let mut survey = Self {
            disk,
            looked_at: 0,
            orphans: Vec::new(),
            unsettled: Vec::new(),
            protected: Vec::new(),
            refusals: Vec::new(),
            expired: Vec::new(),
        };

        if holdings.invitations.is_empty() {
            survey.refusals.push(Refusal::NoInvitations);
        }
        if let Some(folder) = listed
            .iter()
            .filter_map(|path| owner_of(path).map(|id| (id, path)))
            .find(|(id, _)| *id > holdings.highest_id)
            .and_then(|(id, path)| path.split_once('/').map(|(folder, _)| format!("{folder}/{id}/")))
        {
            survey.refusals.push(Refusal::FolderAboveHighestId {
                folder,
                highest: holdings.highest_id,
            });
        }
        let present: HashSet<&str> = listed.iter().map(String::as_str).collect();
        let mut missing: Vec<String> = holdings
            .named
            .intersection(&named_after)
            .filter(|key| FOLDERS.iter().any(|folder| key.starts_with(&format!("{folder}/"))))
            .filter(|key| !present.contains(key.as_str()))
            .cloned()
            .collect();
        if !missing.is_empty() {
            missing.sort();
            survey.refusals.push(Refusal::MissingKeys(missing));
        }

        let mut protected: HashMap<u64, usize> = HashMap::new();
        for path in &listed {
            let Some(id) = owner_of(path) else {
                continue;
            };
            if holdings.invitations.get(&id).is_some_and(|holder| holder.protected) {
                *protected.entry(id).or_default() += 1;
                continue;
            }
            survey.looked_at += 1;
            if holdings.named.contains(path) || named_after.contains(path) {
                continue;
            }
            let Some(why) = why_orphaned(path, id, holdings.invitations.get(&id)) else {
                continue;
            };
            let metadata = match survey.disk.metadata(path).await {
                Ok(metadata) => metadata,
                Err(error) if error.is::<NotFound>() => continue,
                Err(error) => return Err(error),
            };
            if !settled(metadata.last_modified) {
                survey.unsettled.push(path.clone());
                continue;
            }
            survey.orphans.push(Orphan {
                path: path.clone(),
                invitation_id: id,
                why,
                bytes: metadata.size,
            });
        }
        let mut protected: Vec<(String, usize)> = protected
            .into_iter()
            .map(|(id, files)| (holdings.invitations[&id].slug.clone(), files))
            .collect();
        protected.sort();
        survey.protected = protected;

        survey.expired = expired_quarantines(&survey.disk).await?;

        Ok(survey)
    }

    /// Why this run may not move anything, if it may not. `force` passes the quarter rule alone.
    pub fn refusal(&self, force: bool) -> Option<String> {
        let mut reasons: Vec<String> = self.refusals.iter().map(ToString::to_string).collect();
        if !force && self.orphans.len() * 4 > self.looked_at {
            reasons.push(format!(
                "{} of the {} files looked at would move, more than a quarter; check the list, then pass --force to move them.",
                self.orphans.len(),
                self.looked_at
            ));
        }

        (!reasons.is_empty()).then(|| reasons.join("\n"))
    }

    pub fn bytes(&self) -> u64 {
        self.orphans.iter().map(|orphan| orphan.bytes).sum()
    }

    /// Moves each orphan into today's quarantine, after reading its row and its time again, so one a row has come
    /// to name since the listing, or uploaded again since, stays where it is. Returns how many moved.
    pub async fn quarantine(&self) -> laravel::Result<Moved> {
        let folder = format!("{QUARANTINE}/{}", laravel::time::today());
        let mut moved = Moved::default();
        for orphan in &self.orphans {
            let result = async {
                if !still_orphaned(orphan).await? || !settled(self.disk.last_modified(&orphan.path).await?) {
                    return Ok(false);
                }
                let to = format!("{folder}/{}", orphan.path);
                self.disk.move_to(&orphan.path, &to).await?;
                tracing::info!("Quarantined `{}` at `{to}`: {}.", orphan.path, orphan.why);

                Ok::<bool, laravel::Error>(true)
            };
            match Box::pin(result).await {
                Ok(true) => moved.files += 1,
                Ok(false) => moved.kept += 1,
                Err(error) if error.is::<NotFound>() => moved.kept += 1,
                Err(error) => {
                    tracing::warn!("`{}` could not be quarantined ({error}).", orphan.path);
                    moved.failed += 1;
                }
            }
        }

        Ok(moved)
    }

    /// Deletes the quarantines older than [`QUARANTINE_DAYS`].
    pub async fn purge(&self) -> laravel::Result<()> {
        for folder in &self.expired {
            self.disk.delete_directory(folder).await?;
            tracing::info!("Deleted the quarantine `{folder}`.");
        }

        Ok(())
    }
}

/// What [`Survey::quarantine`] did.
#[derive(Debug, Default)]
pub struct Moved {
    pub files: usize,
    /// Orphans no longer orphaned, or changed, when their turn came.
    pub kept: usize,
    pub failed: usize,
}

/// Moves a quarantine back where its files were. A file whose place has been taken since stays in the quarantine.
/// Returns how many moved back and how many stayed.
pub async fn restore(date: Date) -> laravel::Result<(usize, Vec<String>)> {
    let (_, disk) = disk()?;
    let folder = format!("{QUARANTINE}/{date}");
    let held: Vec<String> = disk.all_files(&folder).try_collect().await?;
    if held.is_empty() {
        return Err(laravel::Error::msg(format!("There is no quarantine at `{folder}/`.")));
    }

    let (mut restored, mut stayed) = (0, Vec::new());
    for path in &held {
        let original = &path[folder.len() + 1..];
        if disk.exists(original).await? {
            stayed.push(original.to_string());
            continue;
        }
        disk.move_to(path, original).await?;
        tracing::info!("Restored `{original}` from `{folder}/`.");
        restored += 1;
    }
    if stayed.is_empty() {
        disk.delete_directory(&folder).await?;
    }

    Ok((restored, stayed))
}

/// The id of the invitation whose own folder holds this file, if it is in one.
fn owner_of(path: &str) -> Option<u64> {
    let mut parts = path.split('/');
    let (Some(folder), Some(id), Some(_)) = (parts.next(), parts.next(), parts.next()) else {
        return None;
    };
    if !FOLDERS.contains(&folder) || path.split('/').any(|part| part.starts_with('.')) {
        return None;
    }

    id.parse().ok()
}

/// Why nothing points to an unnamed file in invitation `id`'s folder, or none if it is not one prune may move.
fn why_orphaned(path: &str, id: u64, holder: Option<&Holder>) -> Option<Why> {
    let Some(holder) = holder else {
        return Some(Why::NoInvitation);
    };
    let own = path.strip_prefix(&format!("invitations/{id}/"));
    if own.is_some_and(|rest| rest.starts_with("wishes/")) {
        return Some(Why::UnusedAttachment);
    }
    if own.is_some_and(|rest| !rest.contains('/') && rest.starts_with("photo-") && rest.ends_with(".jpg")) {
        return Some(Why::ReplacedPhoto);
    }
    let card = path.strip_prefix(&format!("share-cards/{id}/"));
    if card.is_some_and(|rest| !rest.contains('/')) && holder.card.as_deref().is_some_and(|current| current != path) {
        return Some(Why::OldShareCard);
    }

    None
}

/// Whether a file last changed more than [`SETTLE_DAYS`] ago. A time that can't be read never counts as old.
pub fn settled(last_modified: Option<SystemTime>) -> bool {
    let Some(modified) = last_modified.and_then(|time| Timestamp::try_from(time).ok()) else {
        return false;
    };

    modified < laravel::now().minus(SETTLE_DAYS.days()).timestamp()
}

/// Reads the database again for one orphan: whether its invitation is still missing or unprotected, and whether
/// a row has come to name it.
async fn still_orphaned(orphan: &Orphan) -> laravel::Result<bool> {
    let path = orphan.path.as_str();
    let named = Wish::query().filter(Wish::media_path.eq(path)).count().await?
        + Invitation::query().filter(Invitation::photo.eq(path)).count().await?;
    if named > 0 {
        return Ok(false);
    }
    let holder = match Invitation::find(orphan.invitation_id).await? {
        Some(invitation) => Some(Holder::of(&invitation, &complimentary().await?).await),
        None => None,
    };
    if holder.as_ref().is_some_and(|holder| holder.protected) {
        return Ok(false);
    }

    Ok(why_orphaned(path, orphan.invitation_id, holder.as_ref()).is_some())
}

/// The `pruned/{date}/` folders older than [`QUARANTINE_DAYS`]. A folder not named by a date is left alone.
async fn expired_quarantines(disk: &Disk) -> laravel::Result<Vec<String>> {
    let oldest_kept = laravel::time::today().checked_sub(QUARANTINE_DAYS.days())?;
    let folders: Vec<String> = disk.directories(QUARANTINE).try_collect().await?;

    Ok(folders
        .into_iter()
        .filter(|folder| {
            folder
                .strip_prefix(&format!("{QUARANTINE}/"))
                .and_then(|date| date.parse::<Date>().ok())
                .is_some_and(|date| date < oldest_kept)
        })
        .collect())
}

/// What the database says of the files: the keys its rows name and its invitations.
struct Holdings {
    named: HashSet<String>,
    invitations: HashMap<u64, Holder>,
    /// The highest invitation id ever given, deleted ones included, so a deleted invitation's leftover folder
    /// isn't mistaken for a database older than the files.
    highest_id: u64,
}

struct Holder {
    slug: String,
    /// Kept by the configuration or complimentary: its files are never moved.
    protected: bool,
    /// The share card its links show now, if it could be worked out.
    card: Option<String>,
}

impl Holder {
    async fn of(invitation: &Invitation, complimentary: &HashSet<u64>) -> Self {
        let card = match ShareCard::current(invitation).await {
            Ok(card) => Some(card.path()),
            Err(error) => {
                tracing::warn!(
                    "The share card of invitation {} could not be worked out ({error}); its cards are kept.",
                    invitation.id
                );
                None
            }
        };

        Self {
            slug: invitation.slug.clone(),
            protected: Hosts::current().is_kept(&invitation.slug) || complimentary.contains(&invitation.id),
            card,
        }
    }
}

impl Holdings {
    async fn load() -> laravel::Result<Self> {
        let named = named_keys().await?;
        let complimentary = complimentary().await?;
        let mut invitations = HashMap::new();
        for invitation in Invitation::query().get().await? {
            invitations.insert(invitation.id, Holder::of(&invitation, &complimentary).await);
        }
        let highest_id = db::query!(
            "SELECT MAX(
                COALESCE((SELECT seq FROM sqlite_sequence WHERE name = 'invitations'), 0),
                COALESCE((SELECT MAX(id) FROM invitations), 0)
            )"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or(0);

        Ok(Self {
            named,
            invitations,
            highest_id: u64::try_from(highest_id)?,
        })
    }
}

/// Every key a row names: guests' attachments and the couple's photos.
async fn named_keys() -> laravel::Result<HashSet<String>> {
    let keys = db::query!(
        "SELECT media_path FROM wishes WHERE media_path IS NOT NULL
         UNION SELECT photo FROM invitations WHERE photo IS NOT NULL"
    )
    .select_as::<(String,)>()
    .await?;

    Ok(keys.into_iter().map(|(key,)| key).collect())
}

/// The invitations with a complimentary package, ended or not.
async fn complimentary() -> laravel::Result<HashSet<u64>> {
    let entitlements = Entitlement::query()
        .filter(Entitlement::source.eq(EntitlementSource::Complimentary))
        .get()
        .await?;

    Ok(entitlements
        .into_iter()
        .map(|entitlement| entitlement.invitation_id)
        .collect())
}
