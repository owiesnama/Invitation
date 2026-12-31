use laravel::http::Download;
use laravel::prelude::*;

use crate::http::cache;
use crate::http::handlers::dashboard;
use crate::models::{Invitation, Rsvp, User};
use crate::support::csv::{self, Csv};

/// Every answer of the invitation as a spreadsheet, whatever the page's filters, in every state.
pub async fn show(Authenticated(user): Authenticated<User>, invitation: Invitation) -> laravel::Result<Download> {
    dashboard::authorize(&user, &invitation).await?;

    let wedding = invitation.wedding();
    let time_zone = wedding.shown_tz();
    // Couples abroad read the times, so the headings say where they are kept.
    let zone = format!("({})", wedding.shown_time_zone());
    let rsvps = invitation
        .rsvps()
        .order_by(Rsvp::created_at)
        .order_by(Rsvp::id)
        .get()
        .await?;

    let mut file = Csv::with_headings([
        "الاسم".to_string(),
        "الحضور".to_string(),
        "العدد".to_string(),
        "ملاحظة".to_string(),
        format!("وقت الرد {zone}"),
        format!("آخر تعديل {zone}"),
    ]);
    for rsvp in rsvps {
        file.row([
            rsvp.name,
            if rsvp.attending { "نعم" } else { "لا" }.to_string(),
            rsvp.guests.to_string(),
            rsvp.note.unwrap_or_default(),
            csv::time(rsvp.created_at, &time_zone),
            csv::time(rsvp.updated_at, &time_zone),
        ]);
    }

    let name = format!("{}-rsvps-{}.csv", invitation.slug, csv::today(&time_zone));

    Ok(Download::new(name, file.into_string())
        .content_type("text/csv; charset=utf-8")
        .with_header("cache-control", cache::NO_STORE))
}
