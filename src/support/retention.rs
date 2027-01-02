//! What happens to guests' attachments once an invitation's period is over (P8-5): 76 days after it ends the couple
//! are emailed, and its guests' attachments are removed once that notice has been delivered at least 14 days before
//! and the period has been over for 90. Names and messages, the couple's photo and the share card stay. Nothing is
//! sent or removed while `STORAGE_EXPIRE` is off or the mailer is `log`.

use std::collections::HashSet;

use laravel::auth::MustVerifyEmail;
use laravel::config::mail::{Mail, MailerConfig};
use laravel::db;
use laravel::mail;
use laravel::model::update;
use laravel::storage;
use laravel::time::{Timestamp, ToSpan};
use serde::Serialize;

use crate::config::services::Retention;
use crate::mail::{AttachmentsWillBeRemoved, support_reply_to};
use crate::models::{Entitlement, Invitation, User};
use crate::support::cloudflare_email;
use crate::support::hosts::Hosts;
use crate::support::wedding;

/// Days after the period ends that the couple are emailed.
pub const NOTICE_AFTER_DAYS: i64 = 76;
/// Days after the period ends before guests' attachments may be removed.
pub const REMOVAL_AFTER_DAYS: i64 = 90;
/// Days a delivered notice must be old before the attachments it announced are removed.
pub const NOTICE_DAYS: i64 = 14;

/// How long before a notice's stamp a report that it wasn't delivered may be published and still be about it: the
/// stamp is written just after Cloudflare accepted the notice, and a bounce can follow within seconds.
const UNDELIVERED_BEFORE_STAMP_MINUTES: i64 = 60;

/// Why nothing is sent or removed now, or none when retention runs.
pub fn switched_off() -> Option<String> {
    let mut why = Vec::new();
    if !laravel::config().section::<Retention>().expire {
        why.push("STORAGE_EXPIRE is off");
    }
    if !mail_is_delivered() {
        why.push("the mailer is `log` or not one that delivers, so no notice would reach the couple");
    }

    (!why.is_empty()).then(|| why.join(", and "))
}

/// Whether the default mailer hands email to a provider: Resend, SES or Cloudflare, or a failover through only those.
/// Anything else, `log` or a transport of unknown kind, may accept a notice no couple ever reads.
fn mail_is_delivered() -> bool {
    let config = laravel::config();
    let mail = config.section::<Mail>();

    delivers(mail, &mail.default, 0)
}

fn delivers(mail: &Mail, name: &str, depth: usize) -> bool {
    // A failover that names itself, directly or not, delivers nothing...
    if depth > mail.mailers.len() {
        return false;
    }

    match mail.mailers.get(name) {
        Some(MailerConfig::Resend(_) | MailerConfig::Ses(_)) => true,
        Some(MailerConfig::Custom(custom)) => custom.driver.eq_ignore_ascii_case(cloudflare_email::DRIVER),
        Some(MailerConfig::Failover(failover)) => {
            !failover.mailers.is_empty() && failover.mailers.iter().all(|next| delivers(mail, next, depth + 1))
        }
        _ => false,
    }
}

/// Why an invitation's attachments are never removed: its guests reach it at a domain the configuration names, or it
/// was given a complimentary package, ended or not.
pub fn protection(invitation: &Invitation, complimentary: &HashSet<u64>) -> Option<&'static str> {
    match (
        Hosts::current().is_kept(&invitation.slug),
        complimentary.contains(&invitation.id),
    ) {
        (true, true) => Some("kept by the configuration, complimentary"),
        (true, false) => Some("kept by the configuration"),
        (false, true) => Some("complimentary"),
        (false, false) => None,
    }
}

/// From when its guests' attachments may be removed: 90 days after its period ends, and 14 after the notice, the one
/// delivered or, before it is, one sent at its time or now.
pub fn removal_from(invitation: &Invitation) -> Option<Timestamp> {
    let ends = invitation.expires_at?;
    let notice = invitation
        .files_notice_sent_at
        .unwrap_or_else(|| laravel::now().timestamp().max(days_after(ends, NOTICE_AFTER_DAYS)));

    Some(days_after(ends, REMOVAL_AFTER_DAYS).max(days_after(notice, NOTICE_DAYS)))
}

fn notice_is_due(invitation: &Invitation) -> bool {
    invitation.files_notice_sent_at.is_none()
        && invitation.files_removed_at.is_none()
        && invitation
            .expires_at
            .is_some_and(|ends| laravel::now().timestamp() >= days_after(ends, NOTICE_AFTER_DAYS))
}

fn removal_is_due(invitation: &Invitation) -> bool {
    invitation.files_notice_sent_at.is_some()
        && invitation.files_removed_at.is_none()
        && removal_from(invitation).is_some_and(|from| laravel::now().timestamp() >= from)
}

fn days_after(at: Timestamp, days: i64) -> Timestamp {
    at.checked_add((days * 24).hours()).unwrap_or(Timestamp::MAX)
}

/// What the dashboard says of the guests' attachments once the period is over: from when they will be removed, or
/// when they were. Nothing while retention doesn't run, for a protected invitation, or with no attachment to remove.
#[derive(Debug, Serialize)]
pub struct Removal {
    pub removed_from: Option<Timestamp>,
    pub removed_at: Option<Timestamp>,
}

impl Removal {
    /// `complimentary` is [`Entitlement::complimentary_invitations`], read once by the caller.
    pub async fn of(invitation: &Invitation, complimentary: &HashSet<u64>) -> laravel::Result<Option<Self>> {
        if let Some(removed_at) = invitation.files_removed_at {
            return Ok(Some(Self {
                removed_from: None,
                removed_at: Some(removed_at),
            }));
        }
        if !invitation.lifetime_over()
            || switched_off().is_some()
            || protection(invitation, complimentary).is_some()
            || attachments_of(invitation.id).await?.0 == 0
        {
            return Ok(None);
        }

        Ok(Some(Self {
            removed_from: removal_from(invitation),
            removed_at: None,
        }))
    }
}

/// The invitations whose period is over, as one run of `storage:expire` finds them: those due the notice, those due
/// removal, and those never touched. Taking it changes nothing; [`Expiry::notify`] and [`Expiry::remove`] act on it.
pub struct Expiry {
    pub protected: Vec<Protected>,
    /// Due the notice, but its owner's email address isn't confirmed, as after a change of address: nothing is sent,
    /// and so nothing is removed, until it is.
    pub unconfirmed: Vec<Due>,
    pub notices: Vec<Due>,
    pub removals: Vec<Due>,
}

pub struct Protected {
    pub slug: String,
    pub why: &'static str,
}

/// An invitation due the notice or removal, with its guests' attachments as they were when it was found.
pub struct Due {
    pub invitation: Invitation,
    pub attachments: u64,
    pub bytes: u64,
}

/// What [`Expiry::notify`] did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Notified {
    pub sent: usize,
    /// Sent, but not stamped: the notice was already sent or the period changed meanwhile, so it counts for nothing.
    pub stale: usize,
    /// Not sent: the owner's email address was no longer confirmed.
    pub unconfirmed: usize,
    pub failed: usize,
}

/// What [`Expiry::remove`] did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Removed {
    pub invitations: usize,
    pub attachments: usize,
    pub bytes: u64,
    /// Files whose rows were cleared but which could not be deleted, each logged by path.
    pub failed: usize,
}

impl Expiry {
    pub async fn take() -> laravel::Result<Self> {
        let complimentary = Entitlement::complimentary_invitations().await?;
        let over = Invitation::query()
            .filter(Invitation::expires_at.is_not_null())
            .filter(Invitation::files_removed_at.is_null())
            .order_by(Invitation::id.asc())
            .get()
            .await?;
        let mut expiry = Self {
            protected: Vec::new(),
            unconfirmed: Vec::new(),
            notices: Vec::new(),
            removals: Vec::new(),
        };

        for invitation in over.into_iter().filter(Invitation::lifetime_over) {
            if let Some(why) = protection(&invitation, &complimentary) {
                expiry.protected.push(Protected {
                    slug: invitation.slug.clone(),
                    why,
                });
                continue;
            }
            let (notice, removal) = (notice_is_due(&invitation), removal_is_due(&invitation));
            if !notice && !removal {
                continue;
            }
            let (attachments, bytes) = attachments_of(invitation.id).await?;
            // A notice of nothing to remove would only alarm the couple, and a removal of nothing would announce one...
            if attachments == 0 {
                continue;
            }
            let due = Due {
                invitation,
                attachments,
                bytes,
            };
            if removal {
                expiry.removals.push(due);
            } else if owner_confirmed(&due.invitation).await? {
                expiry.notices.push(due);
            } else {
                expiry.unconfirmed.push(due);
            }
        }

        Ok(expiry)
    }

    /// Emails each couple due the notice, and stamps it only once the mailer has accepted it, for the period it was
    /// sent for. A failure is logged and tried again by the next run.
    pub async fn notify(&self) -> Notified {
        let mut notified = Notified::default();

        for due in &self.notices {
            match send_notice(due).await {
                Ok(Sent::Stamped) => notified.sent += 1,
                Ok(Sent::NotStamped) => notified.stale += 1,
                Ok(Sent::Unconfirmed) => notified.unconfirmed += 1,
                Err(error) => {
                    tracing::warn!(
                        "The notice that invitation {}'s attachments will be removed could not be sent ({error}); the next run tries again.",
                        due.invitation.id
                    );
                    notified.failed += 1;
                }
            }
        }

        notified
    }

    /// Clears the attachments of each invitation due removal and stamps it, in one transaction, then deletes their
    /// files. An invitation that has changed since it was found, such as one given a new period, is left alone.
    pub async fn remove(&self) -> laravel::Result<Removed> {
        let mut removed = Removed::default();

        for due in &self.removals {
            let Some(files) = take_attachments(due).await? else {
                continue;
            };
            removed.invitations += 1;
            removed.attachments += files.len();
            removed.bytes += files.iter().map(|(_, bytes)| *bytes).sum::<u64>();
            let paths: Vec<&String> = files.iter().map(|(path, _)| path).collect();
            removed.failed += delete_files(&paths).await;
            tracing::info!(
                "Removed the {} attachments of invitation {}, 90 days after its period ended and {} days after its notice.",
                files.len(),
                due.invitation.id,
                NOTICE_DAYS
            );
        }

        Ok(removed)
    }
}

/// How many attachments the invitation's wishes hold, and their bytes.
async fn attachments_of(id: u64) -> laravel::Result<(u64, u64)> {
    let counted = db::query!(
        "SELECT COUNT(*), COALESCE(SUM(media_bytes), 0) FROM wishes
         WHERE invitation_id = {id} AND media_path IS NOT NULL"
    )
    .select_as::<(i64, i64)>()
    .await?;
    let (count, bytes) = counted.first().copied().unwrap_or((0, 0));

    Ok((u64::try_from(count)?, u64::try_from(bytes).unwrap_or(0)))
}

async fn owner_confirmed(invitation: &Invitation) -> laravel::Result<bool> {
    Ok(User::find_or_fail(invitation.user_id).await?.has_verified_email())
}

enum Sent {
    Stamped,
    NotStamped,
    Unconfirmed,
}

/// Sends the notice, to a confirmed address only, and stamps it for the period it was sent for.
async fn send_notice(due: &Due) -> laravel::Result<Sent> {
    let invitation = &due.invitation;
    let owner = User::find_or_fail(invitation.user_id).await?;
    if !owner.has_verified_email() {
        return Ok(Sent::Unconfirmed);
    }
    let wedding = invitation.wedding();
    let names = wedding.names();
    let from = removal_from(invitation).unwrap_or(Timestamp::MAX);
    let (removed_from_ar, removed_from_en) = wedding::written_day(from.to_zoned_datetime(wedding.shown_tz()).date());

    // Sent here rather than queued, so the stamp below is written only once the mailer has accepted the notice.
    mail::to(&owner)
        .send(AttachmentsWillBeRemoved {
            name: owner.name.clone(),
            names_ar: names.ar,
            names_en: names.en,
            attachments: due.attachments,
            removed_from_ar,
            removed_from_en,
            // The guests' wishes with an attachment, where each one is downloaded, whichever tab the invitation opens on.
            url: format!(
                "{}/dashboard/invitations/{}/wishes?with_media=true",
                Hosts::current().platform_url(),
                invitation.slug
            ),
            reply_to: support_reply_to(),
        })
        .await?;

    let (id, expires_at) = (invitation.id, invitation.expires_at);
    let sent_at = laravel::now().timestamp();
    db::transaction(async |_tx| {
        let Some(mut current) = Invitation::find(id).await? else {
            return Ok(Sent::NotStamped);
        };
        if current.expires_at != expires_at
            || current.files_notice_sent_at.is_some()
            || current.files_removed_at.is_some()
        {
            return Ok(Sent::NotStamped);
        }
        // A stamp of the platform's, not a change of the couple's: the list's «last change» stays where it was.
        let updated_at = current.updated_at;
        update!(current {
            files_notice_sent_at: Some(sent_at),
            updated_at
        })
        .await?;

        Ok(Sent::Stamped)
    })
    .await
}

/// Clears the invitation's attachments and stamps it, if it is still as it was found and still due, returning the
/// files that were its attachments with their sizes.
async fn take_attachments(due: &Due) -> laravel::Result<Option<Vec<(String, u64)>>> {
    let (id, expires_at, notice) = (
        due.invitation.id,
        due.invitation.expires_at,
        due.invitation.files_notice_sent_at,
    );
    let removed_at = laravel::now().timestamp();

    // The write lock is taken as the transaction begins, so nothing changes the row between the check and the clearing.
    db::transaction(async |tx| {
        let Some(mut current) = Invitation::find(id).await? else {
            return Ok(None);
        };
        if current.expires_at != expires_at
            || current.files_notice_sent_at != notice
            || !removal_is_due(&current)
            || protection(&current, &Entitlement::complimentary_invitations().await?).is_some()
        {
            return Ok(None);
        }

        let files = db::query!(
            tx,
            "SELECT media_path, COALESCE(media_bytes, 0) FROM wishes
             WHERE invitation_id = {id} AND media_path IS NOT NULL"
        )
        .select_as::<(String, i64)>()
        .await?;
        // The couple removed every attachment since the listing: nothing to stamp or announce...
        if files.is_empty() {
            return Ok(None);
        }
        db::query!(
            tx,
            "UPDATE wishes SET media_kind = NULL, media_path = NULL, media_bytes = NULL, media_status = 'pending'
             WHERE invitation_id = {id} AND media_path IS NOT NULL"
        )
        .update()
        .await?;
        let updated_at = current.updated_at;
        update!(current {
            files_removed_at: Some(removed_at),
            updated_at
        })
        .await?;

        Ok(Some(
            files
                .into_iter()
                .map(|(path, bytes)| (path, u64::try_from(bytes).unwrap_or(0)))
                .collect(),
        ))
    })
    .await
}

/// Deletes the files of removed attachments, which no row names any more, and how many could not be. Each failure is
/// logged by path; one in an invitation's folder is quarantined by the next `storage:prune --move`.
async fn delete_files(paths: &[&String]) -> usize {
    if paths.is_empty() {
        return 0;
    }
    let Err(error) = storage::delete_many(paths).await else {
        return 0;
    };

    let failures: Vec<(String, String)> = match error.downcast_ref::<storage::DeleteFailed>() {
        Some(failed) => failed
            .failures()
            .iter()
            .map(|(path, error)| (path.clone(), error.to_string()))
            .collect(),
        None => paths.iter().map(|path| (path.to_string(), error.to_string())).collect(),
    };
    for (path, error) in &failures {
        tracing::warn!(
            "The removed attachment `{path}` could not be deleted ({error}); no wish names it, so `storage:prune` finds it."
        );
    }

    failures.len()
}

/// Forgets the notice of each invitation of the recipient's whose notice a report, published at `published_at`, that
/// an email to them wasn't delivered can be about: stamped at most an hour after the report and at most 14 days
/// before it, with the attachments still there. Without its stamp nothing is removed, and the next run sends the
/// notice again. The address is matched case-insensitively and never logged; returns the invitations forgotten.
pub async fn forget_undelivered_notice(recipient: &str, published_at: Timestamp) -> laravel::Result<Vec<u64>> {
    let stamped = db::query!(
        "SELECT invitations.id FROM invitations JOIN users ON users.id = invitations.user_id
         WHERE LOWER(users.email) = LOWER({recipient})
           AND invitations.files_notice_sent_at IS NOT NULL AND invitations.files_removed_at IS NULL
         ORDER BY invitations.id"
    )
    .select_as::<(i64,)>()
    .await?;
    let mut forgotten = Vec::new();

    for (id,) in stamped {
        let id = u64::try_from(id)?;
        let was_forgotten = db::transaction(async |_tx| {
            let Some(mut current) = Invitation::find(id).await? else {
                return Ok(false);
            };
            let Some(sent_at) = current.files_notice_sent_at else {
                return Ok(false);
            };
            let latest_stamp = published_at
                .checked_add(UNDELIVERED_BEFORE_STAMP_MINUTES.minutes())
                .unwrap_or(Timestamp::MAX);
            if current.files_removed_at.is_some()
                || sent_at > latest_stamp
                || days_after(sent_at, NOTICE_DAYS) < published_at
            {
                return Ok(false);
            }
            let updated_at = current.updated_at;
            update!(current {
                files_notice_sent_at: None::<Timestamp>,
                updated_at
            })
            .await?;

            Ok(true)
        })
        .await?;
        if was_forgotten {
            forgotten.push(id);
        }
    }

    Ok(forgotten)
}

/// Forgets the notice of each of the user's invitations whose attachments are still there, as when their email address
/// changes: a notice sent to the old address may never have reached them, and a bounce of it names an address no
/// account has any more. The next run sends it again, once the new address is confirmed.
pub async fn forget_notices_of(user_id: u64) -> laravel::Result<()> {
    db::query!(
        "UPDATE invitations SET files_notice_sent_at = NULL
         WHERE user_id = {user_id} AND files_notice_sent_at IS NOT NULL AND files_removed_at IS NULL"
    )
    .update()
    .await?;

    Ok(())
}
