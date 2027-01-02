use laravel::auth::Auth;
use laravel::head::schema::{Availability, Brand, Offer, Product};
use laravel::head::{self, Head};
use laravel::inertia::props;
use laravel::prelude::*;
use serde::Serialize;

use crate::config::services::Registration;
use crate::http::Lang;
use crate::http::handlers::marketing::{self, About, RequestBy, Visitor, starts};
use crate::models::{ExchangeRate, Limits, Package, Snapshot, User};
use crate::support::hosts::Hosts;
use crate::support::money::{self, Currency};
use crate::support::package_requests::Contact;
use crate::support::retention;

/// A package on sale as the marketing site shows it, in the page's language: its price in dollars and, in the visitor's
/// currency, approximately, written by `money` as the Package tab writes them.
#[derive(Serialize)]
pub struct PackagePrice {
    slug: String,
    pub(super) name: String,
    pub(super) price: String,
    approximately: Option<String>,
    pub(super) limits: Limits,
    themes_included: usize,
}

impl PackagePrice {
    /// The packages sold now, cheapest first.
    pub async fn on_sale(lang: Lang, also: Option<(&Currency, u64)>) -> laravel::Result<Vec<Self>> {
        Ok(Package::on_sale()
            .await?
            .into_iter()
            .map(|package| Self {
                name: lang.pick(&package.name_ar, &package.name_en).to_string(),
                price: money::in_usd(package.price, lang),
                approximately: also.map(|also| money::approximately(package.price, also, lang)),
                slug: package.slug,
                themes_included: package.limits.themes_included(),
                limits: package.limits,
            })
            .collect())
    }
}

/// One `Product` for each package sold, with its `Offer` in US dollars, the currency it is priced and paid in.
fn products(lang: Lang, packages: &[Snapshot]) -> Head {
    let hosts = Hosts::current();
    let (page, picture) = (
        format!("{}{}", hosts.platform_url(), lang.path("/pricing")),
        marketing::site_picture_url(&hosts),
    );

    packages.iter().fold(Head::new(), |head, package| {
        head.schema(
            Product::new()
                .name(lang.pick(&package.name_ar, &package.name_en))
                .description(lang.pick(
                    "باقة لدعوة إلكترونية واحدة على مرحب، تُدفع مرة واحدة.",
                    "A package for one invitation on Marhab, paid once.",
                ))
                .image(&picture)
                .sku(&package.slug)
                .brand(Brand::new().name(lang.pick("مرحب", "Marhab")))
                .offers(
                    Offer::new()
                        .price(money::usd_decimal(package.price))
                        .currency("USD")
                        .availability(Availability::InStock)
                        .url(&page),
                ),
        )
    })
}

/// The currency a visitor asked for.
#[laravel::query]
pub struct Asked {
    /// A shown currency's code, or `USD` for dollars alone; anything else is ignored.
    pub currency: Option<String>,
}

/// The currency prices are also shown in, with its rate: the one asked for, or else the account's, and only while it
/// has a rate recent enough (`ExchangeRate::current`); none for dollars alone.
pub async fn shown_currency(
    asked: Option<&str>,
    user: Option<&User>,
) -> laravel::Result<Option<(&'static Currency, u64)>> {
    match asked.map(str::trim) {
        Some(code) if code.eq_ignore_ascii_case("USD") => Ok(None),
        Some(code) if let Some(currency) = money::find(code) => {
            Ok(ExchangeRate::current(currency.code).await?.map(|rate| (currency, rate)))
        }
        _ => match user {
            Some(user) => money::shown_to(user).await,
            None => Ok(None),
        },
    }
}

/// The shown currencies a price can be given in now: those with a recent rate, in the order they are shown.
async fn offered_currencies() -> laravel::Result<Vec<&'static Currency>> {
    let recent = ExchangeRate::currencies_shown().await?;

    Ok(money::SHOWN
        .iter()
        .filter(|currency| recent.iter().any(|code| code == currency.code))
        .collect())
}

/// The pricing page: the packages sold now compared, their prices in dollars and approximately in the visitor's currency,
/// and how buying works until checkout exists.
pub async fn show(lang: Lang, auth: Auth<User>, Query(asked): Query<Asked>) -> laravel::Result<Response> {
    let user = auth.user().await?;
    let visitor = Visitor::of(user.as_ref());
    let asks_to_join = !laravel::config().section::<Registration>().open && matches!(visitor, Visitor::Guest);
    let also = shown_currency(asked.currency.as_deref(), user.as_ref()).await?;
    let contact = Contact::current();
    // The other language keeps the currency the page shows, or dollars alone when that was asked for.
    let kept = match (also, asked.currency.as_deref().map(str::trim)) {
        (Some((currency, _)), _) => format!("?currency={}", currency.code),
        (None, Some(code)) if code.eq_ignore_ascii_case("USD") => "?currency=USD".to_string(),
        (None, _) => String::new(),
    };
    head::merge(products(lang, &Package::on_sale().await?));

    Ok(marketing::render(
        lang,
        "Marketing/Pricing",
        About {
            page: "/pricing",
            title: lang.pick("أسعار الباقات · مرحب", "Pricing · Marhab"),
            description: lang.pick(
                "قارنا باقات مرحب وأسعارها بالدولار الأمريكي. صمّما الدعوة وعايناها مجاناً، وتُدفع الباقة مرة واحدة \
                 حين تنشرانها.",
                "Compare Marhab's packages and their prices in US dollars. Design and preview your invitation for \
                 free, and pay once for a package when you publish it.",
            ),
            picture: None,
        },
        props! {
            lang => lang,
            visitor => visitor,
            asks_to_join => asks_to_join,
            start => starts::link("pricing", lang),
            other_language => format!("{}{kept}", lang.other().path("/pricing")),
            gallery => lang.path("/templates"),
            refunds => lang.path("/refunds"),
            address => lang.path("/pricing"),
            packages => PackagePrice::on_sale(lang, also).await?,
            currency => also.map(|(currency, _)| currency.code),
            currencies => offered_currencies().await?,
            request_by => RequestBy::of(&contact),
            // Whether guests' attachments are removed some time after a period ends, as the Package tab says.
            retention => retention::switched_off().is_none(),
        },
    )
    .into_response())
}
