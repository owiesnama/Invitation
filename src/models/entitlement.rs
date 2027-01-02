use std::collections::HashSet;

use laravel::db;
use laravel::model::{create, model, update};
use laravel::prelude::Enum;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::models::{Invitation, InvitationStatus, Limits, MediaKind, Package, Snapshot, User};
use crate::support::money::{self, Unit};

/// How an invitation came to have a package.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EntitlementSource {
    /// Activated by the operator, before checkout exists or for a payment made another way.
    Manual,
    /// Given without a package or a payment, such as to the wedding the platform began with.
    Complimentary,
    /// Activated by a paid order, which `orders.entitlement_id` links to it.
    Order,
}

/// Why an entitlement stopped counting.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EntitlementEnd {
    Upgraded,
    Lapsed,
    Refunded,
    Cancelled,
}

/// A package activated for an invitation, with a copy of the package as it was then: later edits to the package
/// change nothing here. An invitation has at most one that hasn't ended.
#[model]
pub struct Entitlement {
    pub id: u64,
    pub invitation_id: u64,
    pub package_id: Option<u64>,
    /// The package as it was, as JSON; read it with `package()`.
    #[serde(skip)]
    pub snapshot: String,
    /// What was paid, in the smallest unit of `paid_currency`: US cents, or halalas before 2027-01-02.
    pub paid: u64,
    pub paid_currency: Unit,
    pub source: EntitlementSource,
    /// Who granted it and why.
    pub note: String,
    pub started_at: Timestamp,
    pub ended_at: Option<Timestamp>,
    pub end_reason: Option<EntitlementEnd>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Why a package couldn't be activated.
#[derive(Debug, PartialEq, Eq)]
pub enum GrantRefused {
    /// Another grant activated one at the same moment.
    AlreadyHasOne,
    /// An active package is changed only for a pricier one: there are no downgrades.
    NotAnUpgrade,
    /// A complimentary package is ended by the operator before another is granted.
    Complimentary,
    /// What is due changed after it was confirmed, such as the period ending in between.
    Changed,
}

/// What granting a package would do, so the operator sees what is due before confirming.
pub struct Quote {
    /// What is due, in US cents: the full price, or the difference for an upgrade.
    pub due: u64,
    /// The entitlement it replaces and why that one ends, if any.
    pub replaces: Option<(Entitlement, EntitlementEnd)>,
    /// When the new entitlement's period counts from: now, or the first start for an upgrade.
    pub starts: Timestamp,
    pub expires_at: Option<Timestamp>,
}

impl Quote {
    fn same_as(&self, other: &Self) -> bool {
        let replaced = |quote: &Self| {
            quote
                .replaces
                .as_ref()
                .map(|(entitlement, reason)| (entitlement.id, *reason))
        };

        self.due == other.due && replaced(self) == replaced(other)
    }
}

impl Entitlement {
    /// The invitation's entitlement that hasn't ended, if it has one.
    pub async fn active_for(invitation: &Invitation) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::invitation_id.eq(invitation.id))
            .filter(Self::ended_at.is_null())
            .first()
            .await
    }

    /// The invitations given a complimentary package, ended or not, whose files no automated cleanup touches.
    pub async fn complimentary_invitations() -> laravel::Result<HashSet<u64>> {
        let entitlements = Self::query()
            .filter(Self::source.eq(EntitlementSource::Complimentary))
            .get()
            .await?;

        Ok(entitlements
            .into_iter()
            .map(|entitlement| entitlement.invitation_id)
            .collect())
    }

    /// How many of the account's invitations have a package bought for them that hasn't ended.
    pub async fn active_count_for(owner: &User) -> laravel::Result<u64> {
        let ids: Vec<u64> = owner
            .invitations()
            .get()
            .await?
            .iter()
            .map(|invitation| invitation.id)
            .collect();

        Self::query()
            .filter(Self::invitation_id.is_in(ids))
            .filter(Self::ended_at.is_null())
            .filter(Self::source.ne(EntitlementSource::Complimentary))
            .count()
            .await
    }

    /// The package as it was activated. One that doesn't read is logged and counts as having no limits, so a
    /// fault here never closes an invitation guests are using.
    pub fn package(&self) -> Snapshot {
        serde_json::from_str(&self.snapshot).unwrap_or_else(|error| {
            tracing::error!(
                "Entitlement {}'s snapshot doesn't read ({error}); it counts as unlimited.",
                self.id
            );

            Snapshot {
                slug: "unreadable".into(),
                name_ar: String::new(),
                name_en: String::new(),
                price: 0,
                currency: Unit::Usd,
                limits: Limits::default(),
            }
        })
    }

    /// What granting `package` would do: a first grant or one after the last has lapsed, at full price for a period
    /// from now, or an upgrade, for the difference in price and counted from the first start. It is given the package
    /// as it is to be bought, the live one's snapshot or an order's own, so an edit in between changes neither.
    pub async fn quote(invitation: &Invitation, package: &Snapshot) -> laravel::Result<Result<Quote, GrantRefused>> {
        let now = laravel::now().timestamp();
        let fresh = |replaces| Quote {
            due: package.cents(),
            replaces,
            starts: now,
            expires_at: Self::end_of(now, package.limits.days),
        };

        let Some(current) = Self::active_for(invitation).await? else {
            return Ok(Ok(fresh(None)));
        };
        if invitation.lifetime_over() {
            return Ok(Ok(fresh(Some((current, EntitlementEnd::Lapsed)))));
        }
        if current.source == EntitlementSource::Complimentary {
            return Ok(Err(GrantRefused::Complimentary));
        }

        let was = current.package();
        if package.cents() <= was.cents() {
            return Ok(Err(GrantRefused::NotAnUpgrade));
        }
        // Without an end before, the upgrade has none either; and it never brings the end the invitation has, which
        // the operator may have moved, any earlier.
        let counted = was
            .limits
            .days
            .and_then(|_| Self::end_of(current.started_at, package.limits.days));
        let expires_at = match (counted, invitation.expires_at) {
            (Some(counted), Some(current)) => Some(counted.max(current)),
            _ => None,
        };

        Ok(Ok(Quote {
            due: package.cents() - was.cents(),
            starts: current.started_at,
            expires_at,
            replaces: Some((current, EntitlementEnd::Upgraded)),
        }))
    }

    /// Activates the package for the invitation as it is now, ending the one it replaces. One that had lapsed leaves a
    /// published invitation unpublished, to reach guests again only through the publishing check. The partial unique
    /// index refuses a second active one even if two grants race.
    pub async fn grant(
        invitation: &mut Invitation,
        package: &Package,
        paid: u64,
        note: &str,
    ) -> laravel::Result<Result<Self, GrantRefused>> {
        let snapshot = package.snapshot();

        match Self::quote(invitation, &snapshot).await? {
            Ok(quote) => {
                Self::grant_as_quoted(
                    invitation,
                    package.id,
                    &snapshot,
                    paid,
                    EntitlementSource::Manual,
                    note,
                    &quote,
                )
                .await
            }
            Err(refused) => Ok(Err(refused)),
        }
    }

    /// Grants `package`, the package `package_id` as it is to be bought, as `confirmed` said it would, or refuses with
    /// `Changed` if what is due has changed since.
    pub async fn grant_as_quoted(
        invitation: &mut Invitation,
        package_id: u64,
        package: &Snapshot,
        paid: u64,
        source: EntitlementSource,
        note: &str,
        confirmed: &Quote,
    ) -> laravel::Result<Result<Self, GrantRefused>> {
        let quote = match Self::quote(invitation, package).await? {
            Ok(quote) => quote,
            Err(refused) => return Ok(Err(refused)),
        };
        if !quote.same_as(confirmed) {
            return Ok(Err(GrantRefused::Changed));
        }
        let snapshot = serde_json::to_string(package).expect("a snapshot serializes");
        let invitation_id = invitation.id;
        let Quote {
            starts: started_at,
            expires_at,
            replaces,
            ..
        } = quote;
        let lapsed = matches!(replaces, Some((_, EntitlementEnd::Lapsed)));

        let granted = db::transaction(async |_tx| {
            if let Some((mut replaced, reason)) = replaces {
                replaced.end(reason).await?;
            }
            let entitlement = create!(Entitlement {
                invitation_id,
                package_id: Some(package_id),
                snapshot,
                paid,
                paid_currency: Unit::Usd,
                source,
                note,
                started_at,
            })
            .await?;
            invitation.set_expiry(expires_at).await?;
            if lapsed && invitation.status == InvitationStatus::Published {
                invitation.move_to(InvitationStatus::Unpublished).await?;
            }

            Ok(Ok(entitlement))
        })
        .await;

        let granted = match granted {
            Err(error) if db::is_unique_violation(&error) => return Ok(Err(GrantRefused::AlreadyHasOne)),
            other => other?,
        };
        if let Ok(entitlement) = &granted {
            tracing::info!(
                "Package `{}` granted to `{}` for {} (entitlement {}): {note}",
                package.slug,
                invitation.slug,
                money::usd(paid),
                entitlement.id
            );
        }

        Ok(granted)
    }

    /// Ends the invitation's package as refunded or cancelled: it no longer ends, and a published invitation is
    /// unpublished until it has another. Nothing else is touched.
    pub async fn end_for(invitation: &mut Invitation, reason: EntitlementEnd, note: &str) -> laravel::Result<bool> {
        let Some(active) = Self::active_for(invitation).await? else {
            return Ok(false);
        };

        Self::end_active(invitation, active, reason, note).await
    }

    /// Ends entitlement `id` as `end_for` does, only while it is the invitation's active one, so a refund of a payment
    /// ends the package that payment bought and never one that has replaced it since.
    pub async fn end_by_id(
        invitation: &mut Invitation,
        id: u64,
        reason: EntitlementEnd,
        note: &str,
    ) -> laravel::Result<bool> {
        match Self::active_for(invitation).await? {
            Some(active) if active.id == id => Self::end_active(invitation, active, reason, note).await,
            _ => Ok(false),
        }
    }

    async fn end_active(
        invitation: &mut Invitation,
        active: Self,
        reason: EntitlementEnd,
        note: &str,
    ) -> laravel::Result<bool> {
        db::transaction(async |_tx| {
            let mut active = active;
            active.end(reason).await?;
            invitation.set_expiry(None).await?;
            if invitation.status == InvitationStatus::Published {
                invitation.move_to(InvitationStatus::Unpublished).await?;
            }

            Ok(())
        })
        .await?;
        tracing::info!("The package of `{}` ended as {reason:?}: {note}", invitation.slug);

        Ok(true)
    }

    async fn end(&mut self, reason: EntitlementEnd) -> laravel::Result<()> {
        let ended_at = Some(laravel::now().timestamp());
        update!(self {
            ended_at,
            end_reason: Some(reason)
        })
        .await?;

        Ok(())
    }

    /// When a period of `days` from `start` ends, or never.
    pub fn end_of(start: Timestamp, days: Option<u32>) -> Option<Timestamp> {
        days.and_then(|days| start.checked_add((i64::from(days) * 24).hours()).ok())
    }
}

const MEGABYTE: u64 = 1024 * 1024;

/// What an invitation may use: its package's limits as they were bought, or, before it has one, everything, so the
/// couple can try it all in the private preview. Only this reads limits; everything else asks it.
pub struct Allowance {
    package: Option<Snapshot>,
}

impl Allowance {
    pub async fn of(invitation: &Invitation) -> laravel::Result<Self> {
        Ok(Self::from_active(Entitlement::active_for(invitation).await?.as_ref()))
    }

    /// The allowance of an invitation whose entitlement that hasn't ended is `active`, already read.
    pub fn from_active(active: Option<&Entitlement>) -> Self {
        Self {
            package: active.map(Entitlement::package),
        }
    }

    /// The package it was bought with, if it has one.
    pub fn package(&self) -> Option<&Snapshot> {
        self.package.as_ref()
    }

    fn limits(&self) -> Option<&Limits> {
        self.package.as_ref().map(|package| &package.limits)
    }

    pub fn can_publish(&self) -> bool {
        self.package.is_some()
    }

    pub fn allows_theme(&self, slug: &str) -> bool {
        self.limits().is_none_or(|limits| limits.allows_theme(slug))
    }

    /// Whether the couple's palette and font are shown; without, every theme shows its own.
    pub fn allows_looks(&self) -> bool {
        self.limits().is_none_or(|limits| limits.looks)
    }

    pub fn allows_music(&self) -> bool {
        self.limits().is_none_or(|limits| limits.music)
    }

    pub fn allows_media(&self, kind: MediaKind) -> bool {
        self.limits().is_none_or(|limits| limits.wish_media.contains(&kind))
    }

    /// The attachments guests may send, for the wish form.
    pub fn media(&self) -> Vec<MediaKind> {
        [MediaKind::Photo, MediaKind::Audio, MediaKind::Video]
            .into_iter()
            .filter(|kind| self.allows_media(*kind))
            .collect()
    }

    /// Whether an invitation with `wishes` wishes may take no more.
    pub fn is_full(&self, wishes: u64) -> bool {
        self.limits()
            .and_then(|limits| limits.wishes)
            .is_some_and(|most| wishes >= most)
    }

    /// How many RSVPs the invitation may take, or none for no limit.
    pub fn rsvp_limit(&self) -> Option<u64> {
        self.limits().and_then(|limits| limits.rsvps)
    }

    /// Whether an invitation with `answers` RSVPs may take no more.
    pub fn rsvps_full(&self, answers: u64) -> bool {
        self.rsvp_limit().is_some_and(|most| answers >= most)
    }

    /// Whether an invitation with `answers` RSVPs has reached 90% of its limit without filling it, so the couple are
    /// warned in time.
    pub fn rsvps_near_limit(&self, answers: u64) -> bool {
        self.rsvp_limit()
            .is_some_and(|most| answers < most && answers * 10 >= most * 9)
    }

    /// How many bytes the invitation's files may take, or none for no limit.
    pub fn storage_limit(&self) -> Option<u64> {
        self.limits()
            .and_then(|limits| limits.storage_megabytes)
            .map(|megabytes| megabytes * MEGABYTE)
    }

    /// Whether an invitation whose files take `used` bytes is full: less than a megabyte is left.
    pub fn is_storage_full(&self, used: u64) -> bool {
        self.storage_limit()
            .is_some_and(|most| most.saturating_sub(used) < MEGABYTE)
    }

    /// Whether a new file of `bytes` fits beside files that take `used` bytes.
    pub fn has_room(&self, used: u64, bytes: u64) -> bool {
        self.storage_limit()
            .is_none_or(|most| used.saturating_add(bytes) <= most)
    }

    /// Whether a file of `bytes` may take the place of one of `old` bytes: one no larger always may, even over the
    /// limit; a larger one must fit once the old one has gone.
    pub fn has_room_in_place_of(&self, used: u64, old: u64, bytes: u64) -> bool {
        bytes <= old || self.has_room(used.saturating_sub(old), bytes)
    }

    /// The largest file of `kind` a guest may attach, in bytes; the same in every package, which differ in storage.
    pub fn upload_limit(&self, kind: MediaKind) -> u64 {
        match kind {
            MediaKind::Photo | MediaKind::Audio => 10 * MEGABYTE,
            MediaKind::Video => 50 * MEGABYTE,
        }
    }

    /// Whether an invitation whose files take `used` bytes has reached 80% of its storage without filling it.
    pub fn storage_near_limit(&self, used: u64) -> bool {
        self.storage_limit()
            .is_some_and(|most| !self.is_storage_full(used) && used * 10 >= most * 8)
    }
}
