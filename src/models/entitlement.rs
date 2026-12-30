use laravel::db;
use laravel::model::{create, model, update};
use laravel::prelude::Enum;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::models::{Invitation, Limits, MediaKind, Package, Snapshot, User};

/// How an invitation came to have a package.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EntitlementSource {
    /// Activated by the operator, before checkout exists or for a payment made another way.
    Manual,
    /// Given without a package or a payment, such as to the wedding the platform began with.
    Complimentary,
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
    /// What was paid, in halalas.
    pub paid: u64,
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
    /// The invitation already has a package; upgrading or buying again comes later.
    AlreadyHasOne,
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
                limits: Limits::default(),
            }
        })
    }

    /// Activates the package for the invitation, as it is now, and starts the invitation's period. The partial
    /// unique index refuses a second one even if two grants race.
    pub async fn grant(
        invitation: &mut Invitation,
        package: &Package,
        paid: u64,
        note: &str,
    ) -> laravel::Result<Result<Self, GrantRefused>> {
        if Self::active_for(invitation).await?.is_some() {
            return Ok(Err(GrantRefused::AlreadyHasOne));
        }

        let started_at = laravel::now().timestamp();
        let snapshot = serde_json::to_string(&package.snapshot()).expect("a snapshot serializes");
        let expires_at = Self::end_of(started_at, package.limits.days);
        let invitation_id = invitation.id;

        let granted = db::transaction(async |_tx| {
            let entitlement = create!(Entitlement {
                invitation_id,
                package_id: Some(package.id),
                snapshot,
                paid,
                source: EntitlementSource::Manual,
                note,
                started_at,
            })
            .await;

            match entitlement {
                Ok(entitlement) => {
                    update!(invitation { expires_at }).await?;

                    Ok(Ok(entitlement))
                }
                Err(error) if db::is_unique_violation(&error) => Ok(Err(GrantRefused::AlreadyHasOne)),
                Err(error) => Err(error),
            }
        })
        .await?;

        if let Ok(entitlement) = &granted {
            tracing::info!(
                "Package `{}` granted to `{}` for {} halalas (entitlement {}): {note}",
                package.slug,
                invitation.slug,
                paid,
                entitlement.id
            );
        }

        Ok(granted)
    }

    /// When a period of `days` from `start` ends, or never.
    pub fn end_of(start: Timestamp, days: Option<u32>) -> Option<Timestamp> {
        days.and_then(|days| start.checked_add((i64::from(days) * 24).hours()).ok())
    }
}

/// What an invitation may use: its package's limits as they were bought, or, before it has one, everything, so the
/// couple can try it all in the private preview. Only this reads limits; everything else asks it.
pub struct Allowance {
    package: Option<Snapshot>,
}

impl Allowance {
    pub async fn of(invitation: &Invitation) -> laravel::Result<Self> {
        Ok(Self {
            package: Entitlement::active_for(invitation)
                .await?
                .map(|entitlement| entitlement.package()),
        })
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
        self.limits()
            .and_then(|limits| limits.themes.as_ref())
            .is_none_or(|themes| themes.iter().any(|theme| theme == slug))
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
}
