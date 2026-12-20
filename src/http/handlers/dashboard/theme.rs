use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::dashboard::{self, InvitationSummary};
use crate::models::{Invitation, InvitationPolicy, User};
use crate::support::{share_card, themes};

#[laravel::input]
#[validate(authorize(InvitationPolicy::update, route("invitation")))]
pub struct ThemeChoice {
    #[validate(required)]
    pub theme: String,
}

pub async fn edit(Authenticated(user): Authenticated<User>, invitation: Invitation) -> laravel::Result<Page> {
    dashboard::authorize(&user, &invitation).await?;

    Ok(inertia::render(
        "Dashboard/Theme",
        props! {
            invitation => InvitationSummary::of(&invitation),
            themes => themes::library(),
            active_theme => invitation.active_theme(),
            wedding => invitation.wedding(),
        },
    ))
}

pub async fn update(mut invitation: Invitation, Valid(choice): Valid<ThemeChoice>) -> laravel::Result<Redirect> {
    if !themes::exists(&choice.theme) {
        invalid!(theme => "unknown");
    }

    invitation.activate_theme(&choice.theme).await?;
    share_card::refresh(&invitation).await?;
    inertia::flash("theme", "activated")?;

    Ok(Redirect::back())
}
