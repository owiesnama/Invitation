use laravel::inertia::{self, props};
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
    /// Whether the package takes no more answers, or soon won't.
    pub full: bool,
    pub near_limit: bool,
}

impl RsvpStatistics {
    pub async fn of(invitation: &Invitation, allowance: &Allowance) -> laravel::Result<Self> {
        let coming = || invitation.rsvps().filter(Rsvp::attending.eq(true));
        let people: Option<i64> = coming().sum(Rsvp::guests).await?;

        let answers = invitation.rsvps().count().await?;
        let attending = coming().count().await?;

        Ok(Self {
            answers,
            attending,
            people: u64::try_from(people.unwrap_or(0)).unwrap_or(0),
            declined: answers.saturating_sub(attending),
            limit: allowance.rsvp_limit(),
            full: allowance.rsvps_full(answers),
            near_limit: allowance.rsvps_near_limit(answers),
        })
    }
}

/// The couple's answers, newest change first, in every state of the invitation.
pub async fn index(Authenticated(user): Authenticated<User>, invitation: Invitation) -> laravel::Result<Response> {
    dashboard::authorize(&user, &invitation).await?;

    let rsvps = invitation
        .rsvps()
        .order_by(Rsvp::updated_at.desc())
        .order_by(Rsvp::id.desc())
        .paginate(25)
        .await?
        .with_query_string()
        .on_each_side(1);
    // A page past the last, such as after deleting the only answer on it, would show none while there are some.
    if rsvps.total() > 0 && rsvps.current_page() > rsvps.last_page() {
        return Ok(Redirect::to(rsvps.url(rsvps.last_page())).into_response());
    }

    let allowance = invitation.allowance().await?;
    let wedding = invitation.wedding();

    Ok(inertia::render(
        "Dashboard/Rsvps",
        props! {
            invitation => InvitationSummary::of(&invitation),
            rsvps,
            statistics => RsvpStatistics::of(&invitation, &allowance).await?,
            takes_rsvps => invitation.takes_rsvps,
            rsvps_open => invitation.rsvps_open(),
            // Guests see the form only once the invitation is published, whatever the switch says.
            reaches_guests => invitation.is_public(),
            // The midnight that ends the wedding day where it takes place, when answers close. The placeholder's day
            // isn't the couple's, so there is none until they apply their details.
            closes_at => invitation.details.as_ref().and(wedding.end_of_days_after(0)),
            time_zone => wedding.shown_time_zone(),
        },
    )
    .into_response())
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
