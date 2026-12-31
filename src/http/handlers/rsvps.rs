use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{Rule, Rules, ValidRequest, ValidatesRequest, invalid};

use crate::http::CurrentInvitation;
use crate::models::{Invitation, Rsvp};

#[laravel::input]
pub struct RsvpAnswer {
    #[validate(required, max_length(60))]
    pub name: String,
    #[validate(required)]
    pub attending: bool,
    /// The guest included.
    #[validate(required_if(attending, true))]
    pub guests: Option<u64>,
    #[validate(max_length(300))]
    pub note: Option<String>,
}

impl ValidatesRequest for RsvpAnswer {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    // A decline is stored with no one coming, so whatever count its form still holds is let through.
    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(if self.attending {
            rules.field("guests", [Rule::between(1, 10)])
        } else {
            rules
        })
    }
}

impl RsvpAnswer {
    /// How many come: none for a guest who declines, whatever the form sent.
    fn guests(&self) -> u64 {
        if self.attending { self.guests.unwrap_or(1) } else { 0 }
    }

    fn note(&self) -> Option<String> {
        self.note
            .as_deref()
            .map(str::trim)
            .filter(|note| !note.is_empty())
            .map(str::to_string)
    }
}

pub async fn store(
    CurrentInvitation(invitation): CurrentInvitation,
    session: Session,
    answer: ValidRequest<RsvpAnswer>,
) -> laravel::Result<Redirect> {
    let (answer, request) = answer.into_parts();

    refuse_once_closed(&invitation)?;
    allow_another_attempt(&invitation, &request).await?;

    if own_rsvp(&session, &invitation).await?.is_some() {
        invalid!(rsvp => "already_sent");
    }
    // Two guests answering at once may pass the limit by one, as with wishes.
    if invitation.rsvps_full(&invitation.allowance().await?).await? {
        invalid!(rsvp => "full");
    }

    let rsvp = create!(invitation.rsvps() {
        guests: answer.guests(),
        note: answer.note(),
        name: answer.name,
        attending: answer.attending,
    })
    .await?;

    session.put(&own_rsvp_key(&invitation), rsvp.id);
    inertia::flash("rsvp", "sent")?;

    Ok(Redirect::back())
}

/// A guest changes their own answer, also once the invitation is full; declining is how they withdraw.
pub async fn update(
    CurrentInvitation(invitation): CurrentInvitation,
    session: Session,
    answer: ValidRequest<RsvpAnswer>,
) -> laravel::Result<Redirect> {
    let (answer, request) = answer.into_parts();

    refuse_once_closed(&invitation)?;
    allow_another_attempt(&invitation, &request).await?;

    let Some(mut rsvp) = own_rsvp(&session, &invitation).await? else {
        invalid!(rsvp => "not_editable");
    };

    update!(rsvp {
        guests: answer.guests(),
        note: answer.note(),
        name: answer.name,
        attending: answer.attending,
    })
    .await?;
    inertia::flash("rsvp", "updated")?;

    Ok(Redirect::back())
}

/// The answer this browser session gave the invitation, if it still exists.
pub async fn own_rsvp(session: &Session, invitation: &Invitation) -> laravel::Result<Option<Rsvp>> {
    let Some(id) = session.get::<u64>(&own_rsvp_key(invitation)) else {
        return Ok(None);
    };

    invitation.rsvps().filter(Rsvp::id.eq(id)).first().await
}

/// Where the session keeps the guest's own answer, apart for each invitation as wishes are.
pub fn own_rsvp_key(invitation: &Invitation) -> String {
    format!("guest_rsvp.{}", invitation.id)
}

fn refuse_once_closed(invitation: &Invitation) -> laravel::Result<()> {
    if !invitation.rsvps_open() {
        invalid!(rsvp => "closed");
    }

    Ok(())
}

/// Answering and changing an answer share one count, kept apart per invitation.
async fn allow_another_attempt(invitation: &Invitation, request: &Request) -> laravel::Result<()> {
    let attempts = format!("rsvps:{}:{}", invitation.id, request.ip_network());

    if rate_limit::attempt(&attempts, Limit::per_minute(6)).await?.is_err() {
        invalid!(rsvp => "throttled");
    }

    Ok(())
}
