use laravel::model::{create, model, update};
use laravel::time::{Timestamp, ToSpan};

/// How much of a currency one SAR buys, for showing prices approximately in it. Nothing is charged in it.
#[model]
pub struct ExchangeRate {
    pub id: u64,
    pub currency: String,
    /// In millionths: QAR's 0.970667 is 970667.
    pub rate: u64,
    /// Pegged to the US dollar as SAR is, so it never goes stale.
    pub fixed: bool,
    pub set_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl ExchangeRate {
    /// How long a rate the operator set is shown, so a stale price is never presented.
    pub const SHOWN_FOR_DAYS: i64 = 30;

    pub async fn find_by_currency(currency: &str) -> laravel::Result<Option<Self>> {
        Self::query().filter(Self::currency.eq(currency)).first().await
    }

    /// The rate to show prices in, if there is one recent enough.
    pub async fn current(currency: &str) -> laravel::Result<Option<u64>> {
        let oldest = laravel::now().timestamp() - (Self::SHOWN_FOR_DAYS * 24).hours();

        Ok(Self::find_by_currency(currency)
            .await?
            .filter(|rate| rate.fixed || rate.set_at >= oldest)
            .map(|rate| rate.rate))
    }

    /// Sets the currency's rate from now; a fixed one stays fixed.
    pub async fn set(currency: &str, rate: u64) -> laravel::Result<()> {
        let set_at = laravel::now().timestamp();

        match Self::find_by_currency(currency).await? {
            Some(mut existing) => update!(existing { rate, set_at }).await?,
            None => {
                create!(ExchangeRate {
                    currency,
                    rate,
                    fixed: false,
                    set_at
                })
                .await?;
            }
        }

        Ok(())
    }
}
