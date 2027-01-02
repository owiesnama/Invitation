use laravel::model::{create, model, update};
use laravel::time::Timestamp;

use crate::models::{Entitlement, EntitlementEnd, Order};
use crate::support::paddle::{CatalogPrice, Environment, Sold};

/// A price in Paddle's catalog that `paddle:catalog` made or recognised as its own, for one of Paddle's two
/// environments: what a package costs, or what an upgrade to it from another costs. A changed price is a new row,
/// and the old one is archived, as in Paddle.
#[model]
pub struct PaddlePrice {
    pub id: u64,
    /// `Environment::name`.
    pub environment: String,
    /// The package's slug.
    pub package: String,
    /// The slug of the package upgraded from, or none for the full price.
    pub upgrade_from: Option<String>,
    pub paddle_product_id: String,
    pub paddle_price_id: String,
    /// In the smallest unit of `currency`.
    pub amount: u64,
    pub currency: String,
    pub archived_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl PaddlePrice {
    /// The prices sold now in `environment`.
    pub async fn current(environment: Environment) -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::environment.eq(environment.name()))
            .filter(Self::archived_at.is_null())
            .get()
            .await
    }

    /// Keeps a price Paddle holds, once.
    pub async fn record(environment: Environment, price: &CatalogPrice) -> laravel::Result<()> {
        let known = Self::query()
            .filter(Self::paddle_price_id.eq(&price.id))
            .first()
            .await?;
        if known.is_some() {
            return Ok(());
        }

        create!(PaddlePrice {
            environment: environment.name(),
            package: price.package().unwrap_or_default(),
            upgrade_from: price.upgrade_from().map(str::to_owned),
            paddle_product_id: &price.product_id,
            paddle_price_id: &price.id,
            amount: price.unit_price.amount,
            currency: &price.unit_price.currency_code,
        })
        .await?;

        Ok(())
    }

    /// Marks the environment's prices Paddle no longer sells: every current one whose id isn't in `kept`.
    pub async fn archive_all_but(environment: Environment, kept: &[String]) -> laravel::Result<()> {
        let archived_at = Some(laravel::now().timestamp());

        for mut price in Self::current(environment).await? {
            if !kept.contains(&price.paddle_price_id) {
                update!(price { archived_at }).await?;
            }
        }

        Ok(())
    }

    /// What `order`'s transaction is created with: the catalog price for its package (and the one it upgrades from)
    /// at exactly what the order charges, or else a one-off price on the package's product, which covers an order
    /// whose snapshot is older than a price change and an upgrade from a package granted in SAR. `None` while
    /// Paddle has no product for the package: `paddle:catalog --apply` makes one.
    pub async fn sold_for(environment: Environment, order: &Order) -> laravel::Result<Option<Sold>> {
        let upgrade_from = match (order.replaces_reason, order.replaces_id) {
            (Some(EntitlementEnd::Upgraded), Some(id)) => Entitlement::query()
                .filter(Entitlement::id.eq(id))
                .first()
                .await?
                .map(|replaced| replaced.package().slug),
            _ => None,
        };
        let prices = Self::query()
            .filter(Self::environment.eq(environment.name()))
            .filter(Self::package.eq(&order.snapshot.slug))
            .order_by(Self::id.desc())
            .get()
            .await?;
        let in_catalog = prices.iter().find(|price| {
            price.archived_at.is_none()
                && price.upgrade_from == upgrade_from
                && price.amount == order.charged_amount
                && price.currency == order.charged_currency
        });

        Ok(match (in_catalog, prices.first()) {
            (Some(price), _) => Some(Sold::Catalog {
                price_id: price.paddle_price_id.clone(),
            }),
            (None, Some(latest)) => Some(Sold::OneOff {
                product_id: latest.paddle_product_id.clone(),
            }),
            (None, None) => None,
        })
    }
}
