use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::http::handlers::dashboard::rsvps::RsvpStatistics;
use crate::http::handlers::dashboard::{self, InvitationSummary, wishes};
use crate::models::{Invitation, InvitationStatus, User, Wish, WishStatus};
use crate::support::hosts::Hosts;
use crate::support::package_requests;

/// How many of the latest wishes waiting for the couple the Overview shows.
const WAITING_SHOWN: u64 = 3;

#[derive(Serialize)]
struct Counts {
    all: u64,
    pending: u64,
    /// Wishes with a photo, voice note or video.
    with_media: u64,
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
            Some(_) => format!(
                "{}\n{url}",
                invitation.wedding().link_preview(invitation.occasion).title
            ),
            None => url.clone(),
        };

        Some(Self { url, message })
    }
}

/// The Overview tab: the invitation's state and the one thing to do next, publishing, sharing, and its numbers.
pub async fn show(Authenticated(user): Authenticated<User>, invitation: Invitation) -> laravel::Result<Page> {
    dashboard::authorize(&user, &invitation).await?;

    let allowance = invitation.allowance().await?;
    let publishing_problems = invitation.publishing_problems(&allowance);
    let counts = Counts {
        all: invitation.wishes().count().await?,
        pending: wishes::count(&invitation, WishStatus::Pending).await?,
        with_media: invitation
            .wishes()
            .filter(Wish::media_path.is_not_null())
            .count()
            .await?,
    };
    let waiting = invitation
        .wishes()
        .filter(Wish::message_is_public.eq(true) & Wish::status.eq(WishStatus::Pending))
        .order_by(Wish::updated_at.desc())
        .order_by(Wish::id.desc())
        .limit(WAITING_SHOWN)
        .get()
        .await?;
    // An invitation that never took RSVPs shows none of their numbers.
    let rsvps = if invitation.takes_rsvps || invitation.rsvps().count().await? > 0 {
        Some(RsvpStatistics::of(&invitation, &allowance).await?)
    } else {
        None
    };

    Ok(inertia::render(
        "Dashboard/Overview",
        props! {
            customer => &user.name,
            invitation => InvitationSummary::of(&invitation),
            next_step => next_step(&invitation, &publishing_problems, counts.pending),
            publishing_problems,
            // Its guests reach it at a domain the configuration gives it, so only the operator takes it offline.
            can_take_offline => !Hosts::current().is_kept(&invitation.slug),
            share => Share::of(&invitation),
            counts,
            waiting,
            rsvps,
            has_offers => package_requests::has_offers(&invitation).await?,
            time_zone => invitation.wedding().shown_time_zone(),
        },
    ))
}

/// The one thing the invitation needs next, from what keeps it from guests: its details, a theme its package
/// includes, a package, publishing; once guests can open it, the wishes waiting for the couple, or sharing it until
/// the wedding day is over and keeping their wishes after it.
pub fn next_step(invitation: &Invitation, problems: &[&'static str], pending: u64) -> &'static str {
    if invitation.status == InvitationStatus::Archived {
        return "restore";
    }
    if invitation.is_expired() {
        return "renew";
    }
    if invitation.status != InvitationStatus::Published {
        return ["details", "draft", "theme", "looks", "music", "package", "expired"]
            .into_iter()
            .find(|problem| problems.contains(problem))
            .map_or("publish", |problem| match problem {
                "draft" => "details",
                "looks" | "music" => "theme",
                "expired" => "renew",
                problem => problem,
            });
    }

    if pending > 0 {
        "wishes"
    } else if invitation.wedding().days_are_over(0) {
        // Sharing is past: what is left is keeping what guests wrote.
        "keepsake"
    } else {
        "share"
    }
}
