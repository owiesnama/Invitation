use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::Invitation;
use crate::support::share_card;
use crate::support::wedding::Wedding;

/// Applies the details of an invitation never published. Once it has been, guests get them with everything else that
/// waits (`dashboard::updates`).
pub async fn update(mut invitation: Invitation, Valid(details): Valid<Wedding>) -> laravel::Result<Redirect> {
    if invitation.waits_for_update() {
        invalid!(details => "published");
    }

    invitation.save_wedding(&details).await?;
    share_card::refresh(&invitation).await;
    inertia::flash("wedding", "saved")?;

    Ok(Redirect::back())
}
