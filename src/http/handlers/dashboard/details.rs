use laravel::inertia;
use laravel::prelude::*;

use crate::models::Invitation;
use crate::support::share_card;
use crate::support::wedding::Wedding;

pub async fn update(mut invitation: Invitation, Valid(details): Valid<Wedding>) -> laravel::Result<Redirect> {
    invitation.save_wedding(&details).await?;
    share_card::refresh(&invitation).await?;
    inertia::flash("wedding", "saved")?;

    Ok(Redirect::back())
}
