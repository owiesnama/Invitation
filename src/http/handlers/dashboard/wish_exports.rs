use laravel::http::Download;
use laravel::prelude::*;

use crate::http::cache;
use crate::http::handlers::dashboard;
use crate::models::{Invitation, MediaKind, User, Wish, WishStatus};
use crate::support::csv::{self, Csv};

const NONE: &str = "—";

/// Every wish of the invitation as a spreadsheet, whatever the page's filters, in every state. Private messages are
/// the couple's to read, so they are in it, marked as private; attachments are named, since their files stay behind
/// the dashboard's sign-in.
pub async fn show(Authenticated(user): Authenticated<User>, invitation: Invitation) -> laravel::Result<Download> {
    dashboard::authorize(&user, &invitation).await?;

    let wedding = invitation.wedding();
    let time_zone = wedding.shown_tz();
    // Couples abroad read the times, so the headings say where they are kept.
    let zone = format!("({})", wedding.shown_time_zone());
    let wishes = invitation
        .wishes()
        .order_by(Wish::created_at)
        .order_by(Wish::id)
        .get()
        .await?;

    let mut file = Csv::with_headings([
        "الاسم".to_string(),
        "الرسالة".to_string(),
        "ظهور الرسالة".to_string(),
        "حالة الرسالة".to_string(),
        "نوع المرفق".to_string(),
        "ظهور المرفق".to_string(),
        "حالة المرفق".to_string(),
        format!("وقت الإرسال {zone}"),
        format!("آخر تعديل {zone}"),
    ]);
    for wish in wishes {
        let media = wish
            .media_kind
            .map(|kind| (kind, wish.media_is_public, wish.media_status));
        file.row([
            wish.name.as_str(),
            wish.message.as_str(),
            visibility(wish.message_is_public),
            // A private message isn't moderated.
            if wish.message_is_public {
                status(wish.status)
            } else {
                NONE
            },
            media.map_or(NONE, |(kind, _, _)| kind_name(kind)),
            media.map_or(NONE, |(_, public, _)| visibility(public)),
            media.map_or(
                NONE,
                |(_, public, media_status)| if public { status(media_status) } else { NONE },
            ),
            &csv::time(wish.created_at, &time_zone),
            &csv::time(wish.updated_at, &time_zone),
        ]);
    }

    let name = format!("{}-wishes-{}.csv", invitation.slug, csv::today(&time_zone));

    Ok(Download::new(name, file.into_string())
        .content_type("text/csv; charset=utf-8")
        .with_header("cache-control", cache::NO_STORE))
}

fn visibility(public: bool) -> &'static str {
    if public { "عامة" } else { "خاصة" }
}

fn status(status: WishStatus) -> &'static str {
    match status {
        WishStatus::Pending => "بانتظار الموافقة",
        WishStatus::Approved => "معروضة",
        WishStatus::Rejected => "مرفوضة",
    }
}

fn kind_name(kind: MediaKind) -> &'static str {
    match kind {
        MediaKind::Photo => "صورة",
        MediaKind::Audio => "رسالة صوتية",
        MediaKind::Video => "فيديو",
    }
}
