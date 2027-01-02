use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::http::Lang;
use crate::http::handlers::dashboard::{self, InvitationSummary};
use crate::models::{
    Allowance, Entitlement, EntitlementEnd, Invitation, MediaKind, Order, OrderStatus, Package, Snapshot, StorageUsed,
    User,
};
use crate::support::hosts::Hosts;
use crate::support::money;
use crate::support::package_requests::{Contact, Links, Request};
use crate::support::retention::{self, Removal};
use crate::support::{checkout, themes};

/// A package on sale, with its price as the account reads it and how to ask for it.
#[derive(Serialize)]
struct Priced {
    #[serde(flatten)]
    package: Snapshot,
    /// The library's themes it allows, counted as the pricing page counts them.
    themes_included: usize,
    price_shown: String,
    /// None when the invitation can't take it now: it has this one, a pricier one or a complimentary one.
    request: Option<Requested>,
    /// Whether the invitation's design isn't among its themes, so it couldn't be published as it is under it.
    excludes_design: bool,
}

/// What asking for a package would cost this invitation, and the links that ask.
#[derive(Serialize)]
struct Requested {
    due_shown: String,
    upgrade: bool,
    #[serde(flatten)]
    links: Links,
}

async fn priced(
    invitation: &Invitation,
    also: Option<(&money::Currency, u64)>,
    contact: &Contact,
) -> laravel::Result<Vec<Priced>> {
    let address = Hosts::current().invitation_url(invitation);
    let mut offers = Vec::new();

    for package in Package::sold().await? {
        let snapshot = package.snapshot();
        let request = Entitlement::quote(invitation, &snapshot).await?.ok().map(|quote| {
            let due_shown = money::price(quote.due, also, Lang::Ar);
            let upgrade = matches!(quote.replaces, Some((_, EntitlementEnd::Upgraded)));
            let links = contact.links(&Request {
                address: &address,
                package: &package.name_ar,
                due: &due_shown,
                upgrade,
            });

            Requested {
                due_shown,
                upgrade,
                links,
            }
        });

        offers.push(Priced {
            price_shown: money::price(package.price, also, Lang::Ar),
            themes_included: package.limits.themes_included(),
            excludes_design: !package.limits.allows_theme(&invitation.theme),
            package: snapshot,
            request,
        });
    }

    Ok(offers)
}

/// An order the invitation has yet to pay, to go back to or cancel.
#[derive(Serialize)]
struct OpenOrder {
    id: u64,
    failed: bool,
    package: String,
    due_shown: String,
}

/// The invitation's package, what it includes and when it ends.
#[derive(Serialize)]
struct ActivePackage<'a> {
    #[serde(flatten)]
    package: &'a Snapshot,
    themes_included: usize,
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

/// The Package tab: the invitation's package, the packages it can ask for, and the storage its files take.
pub async fn show(Authenticated(user): Authenticated<User>, invitation: Invitation) -> laravel::Result<Page> {
    dashboard::authorize(&user, &invitation).await?;

    let allowance = invitation.allowance().await?;
    let contact = Contact::current();

    Ok(inertia::render(
        "Dashboard/Package",
        props! {
            customer => &user.name,
            invitation => InvitationSummary::of(&invitation),
            storage => Storage::of(&invitation, &allowance).await?,
            time_zone => invitation.wedding().shown_time_zone(),
            package => allowance.package().map(|package| ActivePackage {
                package,
                themes_included: package.limits.themes_included(),
                ends_at: invitation.expires_at,
                ends_before_wishes_close: invitation.ends_before_wishes_close(),
            }),
            packages => priced(&invitation, money::shown_to(&user).await?, &contact).await?,
            can_request => contact.is_set(),
            // Whether this account pays online, and the order it has yet to pay.
            checkout => checkout::is_open_for(&user),
            open_order => match Order::open_for(&invitation).await? {
                Some(order) if checkout::is_open_for(&user) => Some(OpenOrder {
                    id: order.id,
                    failed: order.status == OrderStatus::Failed,
                    package: order.snapshot.name_ar,
                    due_shown: money::price(order.due, None, Lang::Ar),
                }),
                _ => None,
            },
            design => &themes::find_or_default(&invitation.theme).name.ar,
            support_email => &contact.email,
        },
    ))
}
