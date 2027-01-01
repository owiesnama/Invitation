use laravel::auth::Auth;
use laravel::inertia::props;
use laravel::prelude::*;
use serde::Serialize;

use crate::config::services::Registration;
use crate::http::Lang;
use crate::http::handlers::marketing::landing::Visitor;
use crate::http::handlers::marketing::{self, About, starts};
use crate::models::{ExchangeRate, Limits, Package, User};
use crate::support::money::{self, Currency};

/// A package on sale as the marketing site shows it, in the page's language: its price in SAR and, in the visitor's
/// currency, approximately, written by `money` as the Package tab writes them.
#[derive(Serialize)]
pub struct PackagePrice {
    slug: String,
    name: String,
    price: String,
    approximately: Option<String>,
    limits: Limits,
}

impl PackagePrice {
    /// The packages sold now, cheapest first.
    pub async fn on_sale(lang: Lang, also: Option<(&Currency, u64)>) -> laravel::Result<Vec<Self>> {
        Ok(Package::on_sale()
            .await?
            .into_iter()
            .map(|package| Self {
                name: lang.pick(&package.name_ar, &package.name_en).to_string(),
                price: money::in_sar(package.price, lang),
                approximately: also.map(|also| money::approximately(package.price, also, lang)),
                slug: package.slug,
                limits: package.limits,
            })
            .collect())
    }
}

/// The currency a visitor asked for.
#[laravel::query]
pub struct Asked {
    /// A shown currency's code, or `SAR` for SAR alone; anything else is ignored.
    pub currency: Option<String>,
}

/// The currency prices are also shown in, with its rate: the one asked for, or else the account's, and only while it
/// has a rate recent enough (`ExchangeRate::current`); none for SAR alone.
pub async fn shown_currency(
    asked: Option<&str>,
    user: Option<&User>,
) -> laravel::Result<Option<(&'static Currency, u64)>> {
    let currency = match asked.map(str::trim) {
        Some(code) if code.eq_ignore_ascii_case("SAR") => return Ok(None),
        Some(code) if money::find(code).is_some() => money::find(code),
        _ => user.and_then(|user| user.currency.as_deref()).and_then(money::find),
    };
    let Some(currency) = currency else {
        return Ok(None);
    };

    Ok(ExchangeRate::current(currency.code).await?.map(|rate| (currency, rate)))
}

/// The shown currencies a price can be given in now: those with a recent rate.
async fn offered_currencies() -> laravel::Result<Vec<&'static Currency>> {
    let mut offered = Vec::new();
    for currency in &money::SHOWN {
        if ExchangeRate::current(currency.code).await?.is_some() {
            offered.push(currency);
        }
    }

    Ok(offered)
}

/// The pricing page: the packages sold now compared, their prices in SAR and approximately in the visitor's currency,
/// and how buying works until checkout exists.
pub async fn show(lang: Lang, auth: Auth<User>, Query(asked): Query<Asked>) -> laravel::Result<Response> {
    let user = auth.user().await?;
    let visitor = Visitor::of(user.as_ref());
    let asks_to_join = !laravel::config().section::<Registration>().open && matches!(visitor, Visitor::Guest);
    let also = shown_currency(asked.currency.as_deref(), user.as_ref()).await?;

    Ok(marketing::render(
        lang,
        "Marketing/Pricing",
        About {
            page: "/pricing",
            title: lang.pick("أسعار الباقات · مرحب", "Pricing · Marhab"),
            description: lang.pick(
                "قارنا باقات مرحب وأسعارها بالريال السعودي. صمّما الدعوة وعايناها مجاناً، وتُدفع الباقة مرة واحدة \
                 حين تنشرانها.",
                "Compare Marhab's packages and their prices in Saudi riyals. Design and preview your invitation for \
                 free, and pay once for a package when you publish it.",
            ),
            picture: None,
        },
        props! {
            lang => lang,
            visitor => visitor,
            asks_to_join => asks_to_join,
            start => starts::link("pricing", lang),
            other_language => lang.other().path("/pricing"),
            address => lang.path("/pricing"),
            packages => PackagePrice::on_sale(lang, also).await?,
            currency => also.map(|(currency, _)| currency.code),
            currencies => offered_currencies().await?,
        },
    )
    .into_response())
}
