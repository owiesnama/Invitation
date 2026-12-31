use laravel::db;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::dashboard::settings;
use crate::models::{Invitation, InvitationPolicy, SlugRedirect};
use crate::support::hosts::Hosts;

#[laravel::input]
#[validate(authorize(InvitationPolicy::update, route("invitation")))]
pub struct NewSlug {
    /// The invitation's new subdomain.
    #[transform(lowercase)]
    #[validate(required)]
    pub slug: String,
}

/// Gives the invitation another subdomain. Its old one keeps sending guests' links on to the new one.
pub async fn update(mut invitation: Invitation, Valid(form): Valid<NewSlug>) -> laravel::Result<Redirect> {
    // Its guests reach it where the configuration says, which names its subdomain.
    if Hosts::current().is_kept(&invitation.slug) {
        laravel::abort!(403);
    }
    if form.slug == invitation.slug {
        return Ok(redirect!(settings::show, &invitation));
    }
    if let Some(problem) = Invitation::slug_problem(&form.slug, Some(&invitation)).await? {
        invalid!(slug => problem);
    }
    // Each old subdomain is kept from everyone else, so one invitation can't hold many; going back to one keeps
    // the count.
    let going_back = SlugRedirect::find_by_slug(&form.slug).await?.is_some();
    if !going_back && SlugRedirect::count_for(&invitation).await? >= SlugRedirect::MOST_PER_INVITATION {
        invalid!(slug => "too_many");
    }

    // Another form may take the subdomain between the check and the rename; the unique indexes have the last word.
    match invitation.rename(&form.slug).await {
        Ok(()) => {}
        Err(error) if db::is_unique_violation(&error) => invalid!(slug => "taken"),
        Err(error) => return Err(error),
    }
    inertia::flash("address", "changed")?;

    Ok(redirect!(settings::show, &invitation))
}
