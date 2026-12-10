use laravel::inertia;
use laravel::prelude::*;

use crate::support::wedding::{self, Wedding};

pub async fn update(Valid(details): Valid<Wedding>) -> laravel::Result<Redirect> {
    wedding::save(&details).await?;
    inertia::flash("wedding", "saved")?;

    Ok(Redirect::back())
}
