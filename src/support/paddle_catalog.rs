//! Paddle's catalog, made from the packages on sale: a product per package, its full price, and a price for each
//! upgrade to it from a cheaper package. The `packages` table is the source. `paddle:catalog` reads Paddle and says
//! what differs; with `--apply` it creates what is missing, archives what is no longer sold, and keeps Paddle's ids
//! in `paddle_prices`. It recognises its own by the package's slug in each product's and price's `custom_data`, and
//! never touches a product or price without one.

use crate::models::{Package, PaddlePrice};
use crate::support::checkout::{self, Mode};
use crate::support::money::{self, Unit};
use crate::support::paddle::{self, Api, CatalogPrice, NewPrice, Product, TAX_MODE};

/// A price the catalog should hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wanted {
    pub package: String,
    pub upgrade_from: Option<String>,
    /// In US cents.
    pub amount: u64,
    /// What Paddle shows for it.
    pub description: String,
}

/// The full price of `package`, then the difference from each cheaper package on sale.
pub fn wanted_for(package: &Package, on_sale: &[Package]) -> Vec<Wanted> {
    let full = Wanted {
        package: package.slug.clone(),
        upgrade_from: None,
        amount: package.price,
        description: package.name_en.clone(),
    };
    let upgrades = on_sale
        .iter()
        .filter(|cheaper| cheaper.price < package.price)
        .map(|cheaper| Wanted {
            package: package.slug.clone(),
            upgrade_from: Some(cheaper.slug.clone()),
            amount: package.price - cheaper.price,
            description: format!("{}, upgrade from {}", package.name_en, cheaper.name_en),
        });

    std::iter::once(full).chain(upgrades).collect()
}

/// «أساسية · Basic», the product's name in Paddle, on its invoices too.
pub fn product_name(package: &Package) -> String {
    format!("{} · {}", package.name_ar, package.name_en)
}

/// What a run found and did.
#[derive(Debug, Default)]
pub struct Report {
    /// What is in place and what differs, a line each.
    pub lines: Vec<String>,
    /// How many changes Paddle's catalog needed.
    pub changes: usize,
}

impl Report {
    fn same(&mut self, line: String) {
        self.lines.push(format!("  ok      {line}"));
    }

    fn change(&mut self, verb: &str, line: String) {
        self.changes += 1;
        self.lines.push(format!("  {verb:<7} {line}"));
    }
}

/// Compares Paddle's catalog with the packages on sale. With `apply`, makes Paddle's match and keeps its price ids;
/// without, changes nothing anywhere.
pub async fn sync(api: &Api, apply: bool) -> laravel::Result<Result<Report, paddle::Error>> {
    let packages = Package::sold().await?;
    let (products, prices) = match read(api).await {
        Ok(catalog) => catalog,
        Err(error) => return Ok(Err(error)),
    };
    let currency = Unit::Usd.code();
    let mut report = Report::default();
    let mut kept: Vec<CatalogPrice> = Vec::new();

    for package in &packages {
        let name = product_name(package);
        let product = match products.iter().find(|product| product.package() == Some(&package.slug)) {
            Some(product) if product.name == name => {
                report.same(format!("product {name}"));
                Some(product.id.clone())
            }
            Some(product) => {
                report.change("rename", format!("product {} to {name}", product.name));
                if apply && let Err(error) = api.rename_product(&product.id, &name).await {
                    return Ok(Err(error));
                }
                Some(product.id.clone())
            }
            None => {
                report.change("create", format!("product {name}"));
                match apply {
                    true => match api.create_product(&name, &package.slug).await {
                        Ok(created) => Some(created.id),
                        Err(error) => return Ok(Err(error)),
                    },
                    false => None,
                }
            }
        };

        for wanted in wanted_for(package, &packages) {
            let line = format!("price {}: {}", wanted.description, money::usd(wanted.amount));
            let in_place = prices.iter().find(|price| {
                Some(&price.product_id) == product.as_ref()
                    && price.package() == Some(&wanted.package)
                    && price.upgrade_from() == wanted.upgrade_from.as_deref()
                    && price.unit_price.amount == wanted.amount
                    && price.unit_price.currency_code == currency
                    && price.tax_mode == TAX_MODE
                    && !kept.iter().any(|kept| kept.id == price.id)
            });
            match (in_place, &product) {
                (Some(price), _) => {
                    report.same(line);
                    kept.push(price.clone());
                }
                (None, Some(product_id)) if apply => {
                    report.change("create", line);
                    let new = NewPrice {
                        product_id,
                        description: &wanted.description,
                        amount: wanted.amount,
                        currency,
                        package: &wanted.package,
                        upgrade_from: wanted.upgrade_from.as_deref(),
                    };
                    match api.create_price(&new).await {
                        Ok(created) => kept.push(created),
                        Err(error) => return Ok(Err(error)),
                    }
                }
                (None, _) => report.change("create", line),
            }
        }
    }

    // Its own prices that nothing above kept: an old amount, a package or an upgrade no longer sold.
    for price in &prices {
        if price.package().is_none() || kept.iter().any(|kept| kept.id == price.id) {
            continue;
        }
        report.change(
            "archive",
            format!(
                "price {} ({}{}: {} {})",
                price.id,
                price.package().unwrap_or_default(),
                price
                    .upgrade_from()
                    .map(|from| format!(" from {from}"))
                    .unwrap_or_default(),
                price.unit_price.amount,
                price.unit_price.currency_code
            ),
        );
        if apply && let Err(error) = api.archive_price(&price.id).await {
            return Ok(Err(error));
        }
    }

    if apply {
        for price in &kept {
            PaddlePrice::record(api.environment(), price).await?;
        }
        let kept: Vec<String> = kept.into_iter().map(|price| price.id).collect();
        PaddlePrice::archive_all_but(api.environment(), &kept).await?;
    }

    Ok(Ok(report))
}

async fn read(api: &Api) -> Result<(Vec<Product>, Vec<CatalogPrice>), paddle::Error> {
    Ok((api.products().await?, api.prices().await?))
}

/// What the startup log says while checkout is on and a package on sale has no current full price in
/// `paddle_prices` for the environment: its orders would be refused.
pub async fn startup_warning() -> Option<String> {
    if checkout::mode() == Mode::Requests {
        return None;
    }
    let environment = Api::configured().ok()?.environment();
    let (packages, prices) = match (Package::sold().await, PaddlePrice::current(environment).await) {
        (Ok(packages), Ok(prices)) => (packages, prices),
        _ => return None,
    };
    let missing: Vec<&str> = packages
        .iter()
        .filter(|package| {
            !prices
                .iter()
                .any(|price| price.package == package.slug && price.upgrade_from.is_none())
        })
        .map(|package| package.slug.as_str())
        .collect();

    (!missing.is_empty()).then(|| {
        format!(
            "CHECKOUT is on, and Paddle's {} catalog has no price for {}: run `paddle:catalog --apply`.",
            environment.name(),
            missing.join(", ")
        )
    })
}
