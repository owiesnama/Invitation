pub mod archive;
pub mod details;
pub mod drafts;
pub mod invitation_copies;
pub mod invitations;
pub mod music;
pub mod photos;
pub mod preview;
pub mod publication;
pub mod rsvp_exports;
pub mod rsvp_settings;
pub mod rsvps;
pub mod share_card;
pub mod slugs;
pub mod theme;
pub mod theme_settings;
pub mod wish_exports;
pub mod wish_media;
pub mod wishes;

use laravel::pagination::Paginator;
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Invitation, InvitationPolicy, User};
use crate::support::hosts::Hosts;

/// What every dashboard page knows about the invitation it shows.
#[derive(Serialize)]
pub struct InvitationSummary {
    pub slug: String,
    /// Where guests open it.
    pub url: String,
    /// The couple's names in Arabic, to tell their invitation apart.
    pub groom: String,
    pub bride: String,
    /// `draft`, `published`, `unpublished`, `archived` or `expired`.
    pub state: &'static str,
}

impl InvitationSummary {
    pub fn of(invitation: &Invitation) -> Self {
        let wedding = invitation.wedding();

        Self {
            slug: invitation.slug.clone(),
            url: Hosts::current().invitation_url(invitation),
            groom: wedding.groom.ar,
            bride: wedding.bride.ar,
            state: invitation.state(),
        }
    }
}

/// Guests' names and words, which no shared cache or browser history should keep.
pub const KEEP_OUT_OF_CACHES: [(&str, &str); 1] = [("cache-control", "private, no-store")];

/// The search the couple typed, trimmed, or none for an empty box.
pub fn search_term(q: &Option<String>) -> Option<&str> {
    q.as_deref().map(str::trim).filter(|q| !q.is_empty())
}

/// The last page, for a page past it, such as after deleting or moderating away the only row on it, which would show
/// none while there are some.
pub fn past_the_last<T>(page: &Paginator<T>) -> Option<Redirect> {
    (page.total() > 0 && page.current_page() > page.last_page()).then(|| Redirect::to(page.url(page.last_page())))
}

/// Only the invitation's owner may see or change anything of it.
pub async fn authorize(user: &User, invitation: &Invitation) -> laravel::Result<()> {
    user.authorize(InvitationPolicy::update, invitation).await
}
