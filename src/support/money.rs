//! Amounts in US dollars, which packages are priced, charged and refunded in, held as integer cents, and how a page
//! writes them. What was granted while packages were priced in SAR keeps its halalas, marked `Unit::Sar`.

use laravel::prelude::Enum;
use serde::{Deserialize, Serialize};

use crate::http::Lang;
use crate::models::{ExchangeRate, User};

/// The currency an amount is kept in: US dollars, or SAR for what was granted before 2027-01-02.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum Unit {
    #[serde(rename = "SAR")]
    Sar,
    #[serde(rename = "USD")]
    Usd,
}

impl Unit {
    /// Its ISO 4217 code, as Paddle takes it.
    pub fn code(self) -> &'static str {
        match self {
            Self::Sar => "SAR",
            Self::Usd => "USD",
        }
    }

    /// What a stored amount without a currency is in: every one written before there were two.
    pub fn before_dollars() -> Self {
        Self::Sar
    }
}

/// `amount` of `unit` in US cents: halalas at the Saudi Central Bank's peg of 3.75 SAR to the dollar, `halalas × 4 /
/// 15` rounded half up, so an upgrade from a package granted in SAR is priced against what that one cost.
pub fn in_cents(amount: u64, unit: Unit) -> u64 {
    match unit {
        Unit::Usd => amount,
        Unit::Sar => (amount * 4 + 7) / 15,
    }
}

/// Reads an amount written in dollars, such as `5` or `5.50`, into cents.
pub fn parse_usd(written: &str) -> Option<u64> {
    let written = written.trim();
    let (dollars, cents) = written.split_once('.').unwrap_or((written, "00"));
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    if !digits(dollars) || !digits(cents) || cents.len() > 2 {
        return None;
    }

    let cents = format!("{cents:0<2}");

    dollars
        .parse::<u64>()
        .ok()?
        .checked_mul(100)?
        .checked_add(cents.parse().ok()?)
}

/// Writes cents as dollars, such as `5 USD` or `5.50 USD`.
pub fn usd(cents: u64) -> String {
    written(cents, Unit::Usd)
}

/// Writes an amount with its currency's code, such as `5 USD` or `99 SAR`, as the operator's commands show it.
pub fn written(amount: u64, unit: Unit) -> String {
    format!("{} {}", number(amount), unit.code())
}

/// Writes cents as a decimal number of dollars with two places, such as `5.00`, as structured data gives a price.
pub fn usd_decimal(cents: u64) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

/// Hundredths as a number: whole when it is, otherwise with two places.
fn number(hundredths: u64) -> String {
    match hundredths % 100 {
        0 => (hundredths / 100).to_string(),
        rest => format!("{}.{rest:02}", hundredths / 100),
    }
}

/// A currency prices are shown in beside the dollar, approximately.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Currency {
    pub code: &'static str,
    /// Its symbol as Arabic readers write it.
    pub ar: &'static str,
    /// Those worth more than 2 dollars are shown to one decimal, so a price isn't off by a tenth.
    #[serde(skip)]
    pub decimals: u8,
}

const fn currency(code: &'static str, ar: &'static str, decimals: u8) -> Currency {
    Currency { code, ar, decimals }
}

/// The Gulf's, then North Africa's.
pub const SHOWN: [Currency; 12] = [
    currency("SAR", "ر.س", 0),
    currency("AED", "د.إ", 0),
    currency("QAR", "ر.ق", 0),
    currency("KWD", "د.ك", 1),
    currency("BHD", "د.ب", 1),
    currency("OMR", "ر.ع", 1),
    currency("EGP", "ج.م", 0),
    currency("SDG", "ج.س", 0),
    currency("LYD", "د.ل", 0),
    currency("TND", "د.ت", 0),
    currency("DZD", "د.ج", 0),
    currency("MAD", "د.م", 0),
];

pub fn find(code: &str) -> Option<&'static Currency> {
    SHOWN.iter().find(|currency| currency.code.eq_ignore_ascii_case(code))
}

/// Reads a rate per dollar, such as `13.25`, into millionths; refused unless above zero with at most six decimals.
pub fn parse_rate(written: &str) -> Option<u64> {
    let written = written.trim();
    let (whole, fraction) = written.split_once('.').unwrap_or((written, "0"));
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    if !digits(whole) || !digits(fraction) || fraction.len() > 6 {
        return None;
    }

    let millionths = whole
        .parse::<u64>()
        .ok()?
        .checked_mul(1_000_000)?
        .checked_add(format!("{fraction:0<6}").parse().ok()?)?;

    // The database keeps signed integers.
    (millionths > 0 && millionths <= i64::MAX as u64).then_some(millionths)
}

/// A price as a page in `lang` shows it: in dollars, and, given a currency and its rate, approximately in that too.
/// The dashboard is in Arabic, «5 دولارات (تقريباً 19 ر.س)»; the English pages write "$5 (approx. 19 SAR)".
pub fn price(cents: u64, also: Option<(&Currency, u64)>, lang: Lang) -> String {
    let dollars = in_usd(cents, lang);

    match also {
        Some(also) => format!("{dollars} {}", approximately(cents, also, lang)),
        None => dollars,
    }
}

/// The dollar part of a price: «5 دولارات» or "$5".
pub fn in_usd(cents: u64, lang: Lang) -> String {
    match lang {
        Lang::Ar => format!("{} {}", number(cents), dollars_counted(cents)),
        Lang::En => format!("${}", number(cents)),
    }
}

/// «دولار» as Arabic counts it: plural from three to ten, singular accusative from eleven to ninety-nine, and the
/// plain singular otherwise, as after a hundred or a fraction.
fn dollars_counted(cents: u64) -> &'static str {
    match (cents % 100, cents / 100 % 100) {
        (0, 3..=10) => "دولارات",
        (0, 11..=99) => "دولاراً",
        _ => "دولار",
    }
}

/// The approximate part of a price, in brackets: «(تقريباً 19 ر.س)» or "(approx. 19 SAR)".
pub fn approximately(cents: u64, (currency, rate): (&Currency, u64), lang: Lang) -> String {
    let amount = converted(cents, rate, currency.decimals);

    match lang {
        Lang::Ar => format!("(تقريباً {amount} {})", currency.ar),
        Lang::En => format!("(approx. {amount} {})", currency.code),
    }
}

/// Cents at `rate` millionths per dollar, rounded half up to the currency's decimals.
fn converted(cents: u64, rate: u64, decimals: u8) -> String {
    let scale = 10u128.pow(u32::from(decimals));
    // Cents are hundredths and the rate millionths, so the product is in hundred-millionths of the currency.
    let units = (u128::from(cents) * u128::from(rate) * scale + 50_000_000) / 100_000_000;

    match decimals {
        0 => units.to_string(),
        _ => format!("{}.{}", units / scale, units % scale),
    }
}

/// The account's chosen currency and its rate, while one is recent enough to show.
pub async fn shown_to(user: &User) -> laravel::Result<Option<(&'static Currency, u64)>> {
    let Some(currency) = user.currency.as_deref().and_then(find) else {
        return Ok(None);
    };

    Ok(ExchangeRate::current(currency.code).await?.map(|rate| (currency, rate)))
}
