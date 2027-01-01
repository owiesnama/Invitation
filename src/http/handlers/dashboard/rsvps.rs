use laravel::inertia::{self, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::http::handlers::dashboard::{self, InvitationSummary};
use crate::models::{Allowance, Invitation, Rsvp, User};
use crate::support::package_requests;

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

/// Which answers the couple look at; a value that doesn't read shows them all.
#[laravel::query]
pub struct Filters {
    /// Those coming, or those who declined.
    pub attending: Option<bool>,
    /// A part of the name or the note.
    #[validate(max_length(100))]
    pub q: Option<String>,
}

/// The couple's answers, newest change first, in every state of the invitation.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    invitation: Invitation,
    Query(filters): Query<Filters>,
) -> laravel::Result<Response> {
    dashboard::authorize(&user, &invitation).await?;

    let q = dashboard::search_term(&filters.q);
    let rsvps = invitation
        .rsvps()
        .filter(filters.attending.map(|attending| Rsvp::attending.eq(attending)))
        .filter(q.map(|q| Rsvp::name.contains(q) | Rsvp::note.contains(q)))
        .order_by(Rsvp::updated_at.desc())
        .order_by(Rsvp::id.desc())
        .paginate(25)
        .await?
        .with_query_string()
        .on_each_side(1);
    if let Some(last) = dashboard::past_the_last(&rsvps) {
        return Ok(last.into_response());
    }

    let allowance = invitation.allowance().await?;
    let wedding = invitation.wedding();

    Ok(inertia::render(
        "Dashboard/Rsvps",
        props! {
            customer => &user.name,
            invitation => InvitationSummary::of(&invitation),
            rsvps,
            attending => filters.attending,
            q => q.unwrap_or_default(),
            statistics => RsvpStatistics::of(&invitation, &allowance).await?,
            has_offers => package_requests::has_offers(&invitation).await?,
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
