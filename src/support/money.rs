//! Amounts in SAR, which packages are priced in, held as integer halalas, and what Paddle is asked to charge for them.

use crate::http::Lang;
use crate::models::{ExchangeRate, User};

/// Reads an amount written in SAR, such as `99` or `99.50`, into halalas.
pub fn parse_sar(written: &str) -> Option<u64> {
    let written = written.trim();
    let (riyals, halalas) = written.split_once('.').unwrap_or((written, "00"));
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    if !digits(riyals) || !digits(halalas) || halalas.len() > 2 {
        return None;
    }

    let halalas = format!("{halalas:0<2}");

    riyals
        .parse::<u64>()
        .ok()?
        .checked_mul(100)?
        .checked_add(halalas.parse().ok()?)
}

/// Writes halalas as SAR, such as `99 SAR` or `99.50 SAR`.
pub fn sar(halalas: u64) -> String {
    match halalas % 100 {
        0 => format!("{} SAR", halalas / 100),
        rest => format!("{}.{rest:02} SAR", halalas / 100),
    }
}

/// Writes halalas as a decimal number of SAR with two places, such as `99.00`, as structured data gives a price.
pub fn sar_decimal(halalas: u64) -> String {
    format!("{}.{:02}", halalas / 100, halalas % 100)
}

/// The currency Paddle charges in. Paddle's list of currencies doesn't show SAR, so until the Phase 6 gate finds it
/// does, it charges US dollars at the riyal's fixed peg, never at a market rate.
pub const CHARGED_IN: Charge = Charge::Usd;

/// A currency Paddle can be asked to charge a package's price in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Charge {
    Sar,
    /// At the Saudi Central Bank's peg of 3.75 SAR to the dollar.
    Usd,
}

impl Charge {
    /// Its ISO 4217 code, as Paddle takes it.
    pub fn code(self) -> &'static str {
        match self {
            Self::Sar => "SAR",
            Self::Usd => "USD",
        }
    }
}

/// An amount to charge, in the smallest unit of its currency.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Charged {
    pub amount: u64,
    pub currency: Charge,
}

/// What Paddle is asked to charge for `halalas`: the only place the amount is worked out.
pub fn charged(halalas: u64) -> Charged {
    charged_in(halalas, CHARGED_IN)
}

/// `halalas` in `currency`: as they are in SAR, or in cents at the peg, `halalas × 4 / 15` rounded half up, in
/// integers, so 99 SAR is 26.40 USD.
pub fn charged_in(halalas: u64, currency: Charge) -> Charged {
    let amount = match currency {
        Charge::Sar => halalas,
        Charge::Usd => (halalas * 4 + 7) / 15,
    };

    Charged { amount, currency }
}

/// A fee as it is stated before paying: its SAR price, and what Paddle charges when that isn't SAR, «99 ر.س، تُدفع
/// 26.40 دولاراً أمريكياً عبر Paddle» or "99 SAR, paid as 26.40 USD through Paddle".
pub fn fee(halalas: u64, lang: Lang) -> String {
    fee_in(halalas, CHARGED_IN, lang)
}

pub fn fee_in(halalas: u64, currency: Charge, lang: Lang) -> String {
    let sar = in_sar(halalas, lang);
    let charged = charged_in(halalas, currency);
    let amount = format!("{}.{:02}", charged.amount / 100, charged.amount % 100);

    match (currency, lang) {
        (Charge::Sar, _) => sar,
        (Charge::Usd, Lang::Ar) => format!("{sar}، تُدفع {amount} دولاراً أمريكياً عبر Paddle"),
        (Charge::Usd, Lang::En) => format!("{sar}, paid as {amount} USD through Paddle"),
    }
}

/// A currency prices are shown in beside SAR, approximately.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Currency {
    pub code: &'static str,
    /// Its symbol as Arabic readers write it.
    pub ar: &'static str,
    /// Those worth more than 10 SAR are shown to one decimal, so a price isn't off by a tenth.
    #[serde(skip)]
    pub decimals: u8,
}

const fn currency(code: &'static str, ar: &'static str, decimals: u8) -> Currency {
    Currency { code, ar, decimals }
}

/// The Gulf's, then North Africa's.
pub const SHOWN: [Currency; 11] = [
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

/// Reads a rate per SAR, such as `13.25`, into millionths; refused unless above zero with at most six decimals.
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

/// A price as a page in `lang` shows it: in SAR, and, given a currency and its rate, approximately in that too. The
/// dashboard is in Arabic, «99 ر.س (تقريباً 96 ر.ق)»; the English pages write "99 SAR (approx. 96 QAR)".
pub fn price(halalas: u64, also: Option<(&Currency, u64)>, lang: Lang) -> String {
    let sar = in_sar(halalas, lang);

    match also {
        Some(also) => format!("{sar} {}", approximately(halalas, also, lang)),
        None => sar,
    }
}

/// The SAR part of a price: «99 ر.س» or "99 SAR".
pub fn in_sar(halalas: u64, lang: Lang) -> String {
    match lang {
        Lang::Ar => {
            let riyals = match halalas % 100 {
                0 => (halalas / 100).to_string(),
                rest => format!("{}.{rest:02}", halalas / 100),
            };
            format!("{riyals} ر.س")
        }
        Lang::En => sar(halalas),
    }
}

/// The approximate part of a price, in brackets: «(تقريباً 96 ر.ق)» or "(approx. 96 QAR)".
pub fn approximately(halalas: u64, (currency, rate): (&Currency, u64), lang: Lang) -> String {
    let amount = converted(halalas, rate, currency.decimals);

    match lang {
        Lang::Ar => format!("(تقريباً {amount} {})", currency.ar),
        Lang::En => format!("(approx. {amount} {})", currency.code),
    }
}

/// Halalas at `rate` millionths per SAR, rounded half up to the currency's decimals.
fn converted(halalas: u64, rate: u64, decimals: u8) -> String {
    let scale = 10u128.pow(u32::from(decimals));
    // Halalas are hundredths and the rate millionths, so the product is in hundred-millionths of the currency.
    let units = (u128::from(halalas) * u128::from(rate) * scale + 50_000_000) / 100_000_000;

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
