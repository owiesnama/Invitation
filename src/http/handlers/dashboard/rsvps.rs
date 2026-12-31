use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::http::handlers::dashboard::{self, InvitationSummary};
use crate::models::{Allowance, Invitation, Rsvp, User};

/// What the couple read of their guests' answers, counted over the whole invitation.
#[derive(Serialize)]
pub struct RsvpStatistics {
    pub answers: u64,
    /// Answers from guests who are coming, and the people they bring.
    pub attending: u64,
    pub people: u64,
    pub declined: u64,
    /// How many answers the package takes, or none for no limit.
    pub limit: Option<u64>,
}

impl RsvpStatistics {
    pub async fn of(invitation: &Invitation, allowance: &Allowance) -> laravel::Result<Self> {
        let coming = || invitation.rsvps().filter(Rsvp::attending.eq(true));
        let people: Option<i64> = coming().sum(Rsvp::guests).await?;

        Ok(Self {
            answers: invitation.rsvps().count().await?,
            attending: coming().count().await?,
            people: people.unwrap_or(0).try_into().unwrap_or(0),
            declined: invitation.rsvps().filter(Rsvp::attending.eq(false)).count().await?,
            limit: allowance.rsvp_limit(),
        })
    }
}

/// The couple's answers, newest change first, in every state of the invitation.
pub async fn index(Authenticated(user): Authenticated<User>, invitation: Invitation) -> laravel::Result<Page> {
    dashboard::authorize(&user, &invitation).await?;

    let allowance = invitation.allowance().await?;
    let wedding = invitation.wedding();
    let rsvps = invitation
        .rsvps()
        .order_by(Rsvp::updated_at.desc())
        .order_by(Rsvp::id.desc())
        .paginate(25)
        .await?
        .on_each_side(1);

    Ok(inertia::render(
        "Dashboard/Rsvps",
        props! {
            invitation => InvitationSummary::of(&invitation),
            rsvps,
            statistics => RsvpStatistics::of(&invitation, &allowance).await?,
            takes_rsvps => invitation.takes_rsvps,
            rsvps_open => invitation.rsvps_open(),
            // The midnight that ends the wedding day where it takes place, when answers close.
            closes_at => wedding.end_of_days_after(0),
            time_zone => wedding.shown_time_zone(),
        },
    ))
}

/// Deletes an answer, such as a duplicate or a prank, which frees its place under the package's limit.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    invitation: Invitation,
    rsvp: Rsvp,
) -> laravel::Result<Redirect> {
    dashboard::authorize(&user, &invitation).await?;

    rsvp.delete().await?;
    inertia::flash("rsvp", "deleted")?;

    Ok(Redirect::back())
}
