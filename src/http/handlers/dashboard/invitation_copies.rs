use laravel::prelude::*;

use crate::http::handlers::dashboard::invitations;
use crate::models::{Invitation, InvitationPolicy, User};

#[laravel::input]
#[validate(authorize(InvitationPolicy::update, route("invitation")))]
pub struct NewCopy {
    /// The copy's subdomain.
    #[transform(lowercase)]
    #[validate(required)]
    pub slug: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    invitation: Invitation,
    Valid(form): Valid<NewCopy>,
) -> laravel::Result<Redirect> {
    let copy = invitations::open_at(&user, &form.slug, invitation.copy_for(&user, &form.slug)).await?;

    Ok(redirect!(invitations::edit, &copy).with("status", "invitation-copied"))
}
