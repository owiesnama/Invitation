use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::User;
use crate::support::money;

#[laravel::input]
#[validate(authenticated)]
pub struct CurrencyChoice {
    /// Empty for dollars alone.
    currency: Option<String>,
}

/// The currency the account sees prices in beside the dollar.
pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(choice): Valid<CurrencyChoice>,
) -> laravel::Result<Redirect> {
    let currency = match choice
        .currency
        .as_deref()
        .map(str::trim)
        .filter(|code| !code.is_empty())
    {
        None => None,
        Some(code) => match money::find(code) {
            Some(currency) => Some(currency.code.to_string()),
            None => invalid!(currency => "unknown"),
        },
    };

    update!(user { currency }).await?;

    Ok(Redirect::back().with("status", "currency-updated"))
}
