use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::http::InvitationVisit;
use crate::http::handlers::{rsvps, wishes};
use crate::models::{Allowance, Invitation, MediaKind, Occasion, Rsvp, Wish, WishStatus};
use crate::support::share_card::ShareCard;
use crate::support::themes::Look;
use crate::support::wedding::{Name, Wedding};

#[derive(Serialize)]
struct InvitationPage {
    theme: String,
    /// The couple are looking at a theme from the dashboard, which may send unsaved details to show instead.
    previewing: bool,
    /// The owner is previewing an invitation guests can't open yet, so the page says so.
    hidden_from_guests: bool,
    /// The preview holds changes guests get only with the next update.
    waiting_for_update: bool,
    /// Whether guests may still send, change and take back wishes; they close some days after the wedding day.
    wishes_open: bool,
    /// Whether the invitation has as many wishes as its package allows; never how many.
    wishes_full: bool,
    /// The attachments its package lets guests send.
    wish_media: Vec<MediaKind>,
    occasion: Occasion,
    wedding: Wedding,
    /// The palette and font pair the owner picked in this theme.
    look: Look,
    /// Where the couple's photo is served, if they added one.
    photo: Option<String>,
    /// The piece guests may play, `none` for no music, or empty for the first piece.
    music: Option<String>,
    approved_wishes: Vec<ApprovedWish>,
    own_wish: Option<OwnWish>,
    /// Whether guests may answer or change their answer: once the couple turn RSVPs on, until the wedding day ends.
    rsvps_open: bool,
    /// Whether the invitation has as many answers as its package allows; never how many, nor anyone else's.
    rsvps_full: bool,
    own_rsvp: Option<OwnRsvp>,
}

#[derive(Serialize)]
struct ApprovedWish {
    name: String,
    /// Absent when only the attachment is public.
    message: Option<String>,
    created_at: Timestamp,
    media: Option<Media>,
}

#[derive(Serialize)]
struct OwnWish {
    name: String,
    message: String,
    status: WishStatus,
    message_is_public: bool,
    media_is_public: bool,
    media: Option<Media>,
}

#[derive(Serialize)]
struct OwnRsvp {
    name: String,
    attending: bool,
    guests: u64,
    note: Option<String>,
}

#[derive(Serialize)]
struct Media {
    kind: MediaKind,
    url: String,
    status: WishStatus,
}

impl Media {
    /// `base` is where the invitation's attachments are served from: its own host for guests, the dashboard for
    /// the couple's preview.
    fn of(wish: &Wish, base: &str) -> Option<Self> {
        wish.media_path.as_ref()?;

        Some(Self {
            kind: wish.media_kind?,
            // The version keeps a replaced file from being served out of the browser's cache...
            url: format!("{base}/{}/media?v={}", wish.id, wish.updated_at.as_second()),
            status: wish.media_status,
        })
    }
}

/// What an invitation's page shows: what guests were given, or, in the couple's preview, what waits in the draft.
pub struct Shown {
    pub theme: String,
    pub look: Look,
    pub wedding: Wedding,
    pub photo_version: Option<String>,
    pub music: Option<String>,
    /// Whether any of it waits for the next update.
    pub waiting: bool,
}

impl Shown {
    pub fn to_guests(invitation: &Invitation, theme: String, allowance: &Allowance) -> Self {
        Self {
            look: invitation.look(&theme, allowance),
            theme,
            wedding: invitation.wedding(),
            photo_version: invitation.photo_version().map(str::to_string),
            music: invitation.music_for_guests(allowance),
            waiting: false,
        }
    }
}

/// Reached by an Inertia visit only from itself, once a guest sends a wish or an answer, so unlike the preview it never
/// needs a full load to link the themes' faces; forcing one would lose the notice the visit brings.
pub async fn show(visit: InvitationVisit, session: Session) -> laravel::Result<Page> {
    let invitation = match visit {
        InvitationVisit::Open(invitation) => invitation,
        InvitationVisit::Closed(invitation) => return Ok(closed(&invitation)),
    };
    let own_wish = wishes::own_wish(&session, &invitation).await?;
    let own_rsvp = rsvps::own_rsvp(&session, &invitation).await?;
    let allowance = invitation.allowance().await?;
    let shown = Shown::to_guests(&invitation, invitation.active_theme(), &allowance);

    render(&invitation, shown, &allowance, own_wish, own_rsvp, false).await
}

/// What guests see once the invitation's lifetime is over: whose it was, and that it has ended. Nothing else it held,
/// so no wishes, photo, music or link preview picture.
fn closed(invitation: &Invitation) -> Page {
    let wedding = invitation.wedding();
    let title = wedding.link_preview(invitation.occasion).title;
    let names = wedding.names();
    head::merge(Head::new().exact_title(&title));

    inertia::render(
        "Closed",
        props! {
            title,
            names => Name { ar: names.ar, en: names.en },
        },
    )
}

/// The invitation's page with what is given to show, as guests or the couple's preview see it.
pub async fn render(
    invitation: &Invitation,
    shown: Shown,
    allowance: &Allowance,
    own_wish: Option<Wish>,
    own_rsvp: Option<Rsvp>,
    previewing: bool,
) -> laravel::Result<Page> {
    let Shown {
        theme,
        look,
        wedding,
        photo_version,
        music,
        waiting,
    } = shown;
    // The preview is served from the dashboard, whose host can't reach the invitation's private attachments...
    let (media_base, photo) = if previewing {
        let dashboard = format!("/dashboard/invitations/{}", invitation.slug);
        (format!("{dashboard}/wishes"), format!("{dashboard}/photo"))
    } else {
        ("/wishes".to_string(), "/photo.jpg".to_string())
    };
    // The version keeps a replaced photo from being served out of the browser's cache.
    let photo = photo_version.map(|version| format!("{photo}?v={version}"));
    let link_preview = wedding.link_preview(invitation.occasion);
    // The page is titled with this invitation's own words, never the platform's name.
    head::merge(Head::new().exact_title(&link_preview.title));
    let share_card = ShareCard::of(invitation.id, &theme, &wedding, &look)?.version;

    let approved_wishes = invitation
        .wishes()
        .filter(
            (Wish::message_is_public.eq(true) & Wish::status.eq(WishStatus::Approved))
                | (Wish::media_is_public.eq(true) & Wish::media_status.eq(WishStatus::Approved)),
        )
        .order_by(Wish::created_at.desc())
        .order_by(Wish::id.desc())
        .limit(500)
        .get()
        .await?
        .into_iter()
        .filter(|wish| wish.has_public_message() || wish.has_public_media())
        .map(|wish| ApprovedWish {
            media: Media::of(&wish, &media_base).filter(|_| wish.has_public_media()),
            message: wish.has_public_message().then_some(wish.message),
            name: wish.name,
            created_at: wish.created_at,
        })
        .collect::<Vec<_>>();

    let wish_media = invitation
        .media_for_guests(
            allowance,
            own_wish.as_ref().is_some_and(|wish| wish.media_path.is_some()),
        )
        .await?;
    let own_wish = own_wish.map(|wish| OwnWish {
        media: Media::of(&wish, &media_base),
        message_is_public: wish.message_is_public,
        media_is_public: wish.media_is_public,
        name: wish.name,
        message: wish.message,
        status: wish.status,
    });

    Ok(inertia::render(
        "Invitation",
        InvitationPage {
            theme,
            previewing,
            hidden_from_guests: previewing && !invitation.is_public(),
            waiting_for_update: waiting,
            wishes_open: invitation.wishes_open(),
            wishes_full: invitation.wishes_full(allowance).await?,
            wish_media,
            occasion: invitation.occasion,
            wedding,
            look,
            photo,
            music,
            approved_wishes,
            own_wish,
            rsvps_open: invitation.rsvps_open(),
            rsvps_full: invitation.takes_rsvps && invitation.rsvps_full(allowance).await?,
            own_rsvp: own_rsvp.map(|rsvp| OwnRsvp {
                name: rsvp.name,
                attending: rsvp.attending,
                guests: rsvp.guests,
                note: rsvp.note,
            }),
        },
    )
    .with_view_data("link_preview", link_preview)
    .with_view_data("share_card_version", share_card))
}
