use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::dashboard::invitations;
use crate::models::{Invitation, InvitationPolicy, Occasion};

#[laravel::input]
#[validate(authorize(InvitationPolicy::update, route("invitation")))]
pub struct NewOccasion {
    #[validate(required)]
    pub occasion: Occasion,
}

/// Changes what the invitation is for, until guests have had it.
pub async fn update(mut invitation: Invitation, Valid(form): Valid<NewOccasion>) -> laravel::Result<Redirect> {
    if !invitation.can_change_occasion() {
        invalid!(occasion => "published");
    }
    if form.occasion != invitation.occasion {
        invitation.change_occasion(form.occasion).await?;
    }

    Ok(redirect!(invitations::edit, &invitation))
}
