use laravel::inertia::{self, props};
use laravel::model::update;
use laravel::prelude::*;
use serde::Serialize;

use crate::http::handlers::dashboard::rsvps::RsvpStatistics;
use crate::http::handlers::dashboard::{self, InvitationSummary, invitations};
use crate::http::handlers::wishes;
use crate::models::{
    Allowance, Entitlement, Invitation, InvitationPolicy, MediaKind, Package, Snapshot, StorageUsed, User, Wish,
    WishStatus,
};
use crate::support::hosts::Hosts;
use crate::support::money;
use crate::support::retention::{self, Removal};

/// Which wishes the couple look at; a value that doesn't read shows them all.
#[laravel::query]
pub struct Filters {
    pub status: Option<WishStatus>,
    /// Messages their guests kept for the couple alone, which need no moderation.
    #[default]
    pub private: bool,
    /// Wishes with a photo, voice note or video.
    #[default]
    pub with_media: bool,
    /// A part of the name or the message.
    #[validate(max_length(100))]
    pub q: Option<String>,
}

#[laravel::input]
#[validate(authorize(InvitationPolicy::update, route("invitation")))]
pub struct Moderation {
    pub status: WishStatus,
}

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

#[derive(Serialize)]
struct Counts {
    all: u64,
    pending: u64,
    approved: u64,
    rejected: u64,
    private: u64,
    /// Wishes with a photo, voice note or video.
    with_media: u64,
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

/// What the owner sends guests, while guests can open the invitation.
#[derive(Serialize)]
struct Share {
    url: String,
    /// The invitation's title and couple's names, then its address: the message WhatsApp opens with.
    message: String,
}

impl Share {
    fn of(invitation: &Invitation) -> Option<Self> {
        if !invitation.is_public() {
            return None;
        }

        let url = Hosts::current().invitation_url(invitation);
        // Until the owner applies details of their own, the names would be the placeholder's, so only the address goes.
        let message = match invitation.details {
            Some(_) => format!("{}\n{url}", invitation.wedding().link_preview().title),
            None => url.clone(),
        };

        Some(Self { url, message })
    }
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    invitation: Invitation,
    Query(filters): Query<Filters>,
) -> laravel::Result<Response> {
    dashboard::authorize(&user, &invitation).await?;

    let q = dashboard::search_term(&filters.q);
    let mut query = invitation
        .wishes()
        .filter(filters.with_media.then(|| Wish::media_path.is_not_null()))
        .filter(q.map(|q| Wish::name.contains(q) | Wish::message.contains(q)));

    if filters.private {
        query = query.filter(Wish::message_is_public.eq(false));
    } else if let Some(status) = filters.status {
        query = query.filter(Wish::message_is_public.eq(true) & Wish::status.eq(status));
    }

    let wishes = query
        .order_by(Wish::updated_at.desc())
        .order_by(Wish::id.desc())
        .paginate(20)
        .await?
        .with_query_string()
        .on_each_side(1);
    if let Some(last) = dashboard::past_the_last(&wishes) {
        return Ok(last.into_response());
    }

    let counts = Counts {
        all: invitation.wishes().count().await?,
        pending: count(&invitation, WishStatus::Pending).await?,
        approved: count(&invitation, WishStatus::Approved).await?,
        rejected: count(&invitation, WishStatus::Rejected).await?,
        private: invitation
            .wishes()
            .filter(Wish::message_is_public.eq(false))
            .count()
            .await?,
        with_media: invitation
            .wishes()
            .filter(Wish::media_path.is_not_null())
            .count()
            .await?,
    };
    let allowance = invitation.allowance().await?;
    // An invitation that never took RSVPs shows none of their numbers.
    let rsvps = if invitation.takes_rsvps || invitation.rsvps().count().await? > 0 {
        Some(RsvpStatistics::of(&invitation, &allowance).await?)
    } else {
        None
    };

    Ok(inertia::render(
        "Dashboard/Wishes",
        props! {
            customer => &user.name,
            invitation => InvitationSummary::of(&invitation),
            wishes,
            counts,
            rsvps,
            storage => Storage::of(&invitation, &allowance).await?,
            time_zone => invitation.wedding().shown_time_zone(),
            status => filters.status,
            private => filters.private,
            with_media => filters.with_media,
            q => q.unwrap_or_default(),
            // An invitation the configuration serves elsewhere has guests depending on it; only the operator deletes it.
            can_delete => !Hosts::current().is_kept(&invitation.slug),
            // The same invitations stay published: their guests reach them at a domain of their own.
            can_take_offline => !Hosts::current().is_kept(&invitation.slug),
            // And keep their subdomain, which the configuration names.
            can_change_address => !Hosts::current().is_kept(&invitation.slug),
            publishing_problems => invitation.publishing_problems(&allowance),
            package => allowance.package().map(|package| ActivePackage {
                package,
                ends_at: invitation.expires_at,
                ends_before_wishes_close: invitation.ends_before_wishes_close(),
            }),
            packages => priced(Package::on_sale().await?, money::shown_to(&user).await?),
            share => Share::of(&invitation),
            // Where a copy would be served, and whether the account may have another invitation.
            address => Hosts::current().url_of(invitations::SLUG_MARK),
            can_copy => !Invitation::limit_reached(&user).await?,
            // Deleting it takes its package with it, unrefunded, so the form says so.
            has_package => allowance.package().is_some(),
        },
    )
    .into_response())
}

pub async fn update(mut wish: Wish, Valid(input): Valid<Moderation>) -> laravel::Result<Redirect> {
    update!(wish { status: input.status }).await?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    invitation: Invitation,
    wish: Wish,
) -> laravel::Result<Redirect> {
    dashboard::authorize(&user, &invitation).await?;

    let media_path = wish.media_path.clone();
    wish.delete().await?;

    if let Some(path) = media_path {
        wishes::delete_unused(&path).await;
    }

    Ok(Redirect::back())
}

async fn count(invitation: &Invitation, status: WishStatus) -> laravel::Result<u64> {
    invitation
        .wishes()
        .filter(Wish::message_is_public.eq(true) & Wish::status.eq(status))
        .count()
        .await
}
