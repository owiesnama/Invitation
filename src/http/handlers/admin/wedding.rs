use laravel::inertia;
use laravel::prelude::*;

use crate::support::share_card;
use crate::support::themes;
use crate::support::wedding::{self, Wedding};

pub async fn update(Valid(details): Valid<Wedding>) -> laravel::Result<Redirect> {
    wedding::save(&details).await?;
    share_card::refresh(&themes::active().await?, &details).await?;
    inertia::flash("wedding", "saved")?;

    Ok(Redirect::back())
}
