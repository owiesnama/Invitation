pub mod details;
pub mod drafts;
pub mod invitation_copies;
pub mod invitations;
pub mod music;
pub mod photos;
pub mod preview;
pub mod share_card;
pub mod theme;
pub mod theme_settings;
pub mod wish_media;
pub mod wishes;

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
}

impl InvitationSummary {
    pub fn of(invitation: &Invitation) -> Self {
        let wedding = invitation.wedding();

        Self {
            slug: invitation.slug.clone(),
            url: Hosts::current().invitation_url(invitation),
            groom: wedding.groom.ar,
            bride: wedding.bride.ar,
        }
    }
}

/// Only the invitation's owner may see or change anything of it.
pub async fn authorize(user: &User, invitation: &Invitation) -> laravel::Result<()> {
    user.authorize(InvitationPolicy::update, invitation).await
}
