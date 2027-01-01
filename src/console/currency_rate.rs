use laravel::console::{Console, command};

use crate::http::Lang;
use crate::models::ExchangeRate;
use crate::support::money;

/// Set how much of a currency one SAR buys, for showing prices approximately in it; nothing is charged in it. A rate
/// is shown for 30 days after it is set, except the Gulf's fixed ones.
#[command("currency:rate")]
pub async fn set_currency_rate(
    /// The currency's code, such as `EGP`.
    currency: String,
    /// How much of it one SAR buys, such as `13.25`: the rate customers actually pay.
    rate: String,
    /// Change a fixed rate, pegged to the US dollar as SAR is.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let Some(currency) = money::find(&currency) else {
        console.error(format!("Prices aren't shown in `{currency}`."));

        return Ok(());
    };
    let Some(millionths) = money::parse_rate(&rate) else {
        console.error(format!(
            "`{rate}` isn't a rate; write how much one SAR buys, such as 13.25."
        ));

        return Ok(());
    };
    let existing = ExchangeRate::find_by_currency(currency.code).await?;
    if existing.as_ref().is_some_and(|existing| existing.fixed) && !force {
        console.error(format!(
            "{}'s rate is fixed to the US dollar, as SAR is. Pass --force to change it anyway.",
            currency.code
        ));

        return Ok(());
    }

    ExchangeRate::set(currency.code, millionths).await?;
    tracing::info!("The rate of {} was set to {rate} per SAR.", currency.code);
    // A worked price, so a slipped decimal point shows at once.
    console.info(format!(
        "1 SAR buys {rate} {} from now: 99 SAR shows as {}.",
        currency.code,
        money::price(9_900, Some((currency, millionths)), Lang::Ar)
    ));

    Ok(())
}
