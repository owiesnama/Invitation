use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::http::handlers::dashboard::{self, InvitationSummary};
use crate::models::{Allowance, Entitlement, Invitation, MediaKind, Package, Snapshot, StorageUsed, User};
use crate::support::money;
use crate::support::retention::{self, Removal};

/// A package on sale, with its price as the account reads it.
#[derive(Serialize)]
struct Priced {
    #[serde(flatten)]
    package: Snapshot,
    price_shown: String,
}

fn priced(packages: Vec<Snapshot>, also: Option<(&money::Currency, u64)>) -> Vec<Priced> {
    packages
        .into_iter()
        .map(|package| Priced {
            price_shown: money::price(package.price, also),
            package,
        })
        .collect()
}

/// The invitation's package, what it includes and when it ends.
#[derive(Serialize)]
struct ActivePackage<'a> {
    #[serde(flatten)]
    package: &'a Snapshot,
    ends_at: Option<laravel::time::Timestamp>,
    ends_before_wishes_close: bool,
}

/// The bytes the invitation's files take against its package's storage.
#[derive(Serialize)]
struct Storage {
    used: u64,
    by_kind: StorageUsed,
    /// None for no limit.
    limit: Option<u64>,
    /// The attachments guests may send, so a kind the package excludes isn't shown at nothing.
    allowed_media: Vec<MediaKind>,
    near_limit: bool,
    full: bool,
    /// Whether guests' attachments are removed after the period: retention runs and the invitation isn't protected.
    retention: bool,
    /// Once the period is over, from when its guests' attachments will be removed, or when they were.
    removal: Option<Removal>,
}

impl Storage {
    async fn of(invitation: &Invitation, allowance: &Allowance) -> laravel::Result<Self> {
        let by_kind = invitation.storage_used().await?;
        let used = by_kind.total();
        let complimentary = Entitlement::complimentary_invitations().await?;

        Ok(Self {
            used,
            by_kind,
            limit: allowance.storage_limit(),
            allowed_media: allowance.media(),
            near_limit: allowance.storage_near_limit(used),
            full: allowance.is_storage_full(used),
            retention: retention::switched_off().is_none()
                && retention::protection(invitation, &complimentary).is_none(),
            removal: Removal::of(invitation, &complimentary).await?,
        })
    }
}

/// The Package tab: the invitation's package or the packages on sale, and the storage its files take.
pub async fn show(Authenticated(user): Authenticated<User>, invitation: Invitation) -> laravel::Result<Page> {
    dashboard::authorize(&user, &invitation).await?;

    let allowance = invitation.allowance().await?;

    Ok(inertia::render(
        "Dashboard/Package",
        props! {
            customer => &user.name,
            invitation => InvitationSummary::of(&invitation),
            storage => Storage::of(&invitation, &allowance).await?,
            time_zone => invitation.wedding().shown_time_zone(),
            package => allowance.package().map(|package| ActivePackage {
                package,
                ends_at: invitation.expires_at,
                ends_before_wishes_close: invitation.ends_before_wishes_close(),
            }),
            packages => priced(Package::on_sale().await?, money::shown_to(&user).await?),
        },
    ))
}
