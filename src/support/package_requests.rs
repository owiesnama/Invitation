//! Asking for a package until checkout exists: a WhatsApp message or an email to the platform naming the invitation,
//! the package and what is due, which the operator answers with how to pay and then grants with `package:grant`.
//! Nothing is stored; the request is the message.

use laravel::config::app::Environment;
use serde::Serialize;

use crate::config::services::Support;
use crate::models::{Entitlement, Invitation, Package};

/// Where couples ask for a package, and visitors to join while sign-up is closed, as the configuration gives it.
#[derive(Clone, Debug, Default)]
pub struct Contact {
    /// The WhatsApp number in digits, as `wa.me` takes it.
    whatsapp: Option<String>,
    pub email: Option<String>,
}

impl Contact {
    pub fn current() -> Self {
        Self::of(laravel::config().section::<Support>())
    }

    /// A number or an address that wouldn't give a working link counts as unset.
    pub fn of(support: &Support) -> Self {
        Self {
            whatsapp: support.whatsapp.as_deref().and_then(whatsapp_number),
            email: support.email.as_deref().and_then(email_address),
        }
    }

    pub fn has_whatsapp(&self) -> bool {
        self.whatsapp.is_some()
    }

    pub fn is_set(&self) -> bool {
        self.whatsapp.is_some() || self.email.is_some()
    }

    /// The links that send this request, either of them none when its contact isn't set.
    pub fn links(&self, request: &Request) -> Links {
        self.message_links(&request.subject(), &request.message())
    }

    /// The links that open a message to the platform already written, with lines broken by `\n`, either of them none
    /// when its contact isn't set.
    pub fn message_links(&self, subject: &str, text: &str) -> Links {
        Links {
            whatsapp: self
                .whatsapp
                .as_ref()
                .map(|number| format!("https://wa.me/{number}?text={}", encoded(text))),
            // RFC 6068 writes a line break in a body as CRLF...
            email: self.email.as_ref().map(|email| {
                format!(
                    "mailto:{email}?subject={}&body={}",
                    encoded(subject),
                    encoded(&text.replace('\n', "\r\n"))
                )
            }),
        }
    }
}

/// `wa.me` takes the number in international form, digits only and the country code first: spaces, dashes and a
/// leading `+` or `00` are dropped, and what is left must be 8 to 15 digits that don't start with a zero, which
/// would be a local number.
fn whatsapp_number(written: &str) -> Option<String> {
    let digits: String = written
        .trim()
        .trim_start_matches('+')
        .chars()
        .filter(|character| !matches!(character, ' ' | '-'))
        .collect();
    let digits = digits.strip_prefix("00").unwrap_or(&digits);

    ((8..=15).contains(&digits.len()) && !digits.starts_with('0') && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| digits.to_string())
}

/// The address goes into a `mailto:` as it is, so one that would end it or start its query is refused.
fn email_address(written: &str) -> Option<String> {
    let email = written.trim();

    (email.contains('@') && !email.contains(|character: char| character.is_whitespace() || "?&#%".contains(character)))
        .then(|| email.to_string())
}

/// What the startup log says about the contact: each setting given but unusable, in any environment, and in
/// production that couples have no way to ask at all.
pub fn startup_warnings(environment: &Environment, support: &Support) -> Vec<String> {
    let contact = Contact::of(support);
    let given = |value: &Option<String>| value.as_deref().is_some_and(|value| !value.trim().is_empty());
    let mut warnings = Vec::new();

    if given(&support.whatsapp) && contact.whatsapp.is_none() {
        warnings.push(
            "SUPPORT_WHATSAPP isn't a usable number: write it in international form, digits only, the country code first \
             and no leading zero. It is ignored."
                .to_string(),
        );
    }
    if given(&support.email) && contact.email.is_none() {
        warnings.push(
            "SUPPORT_EMAIL isn't a usable address: it needs an @ and no spaces, ?, &, # or %. It is ignored."
                .to_string(),
        );
    }
    if environment.is_production() && !contact.is_set() {
        warnings.push(
            "Neither SUPPORT_WHATSAPP nor SUPPORT_EMAIL is set to a usable number or address, so couples have no way \
             to ask for a package."
                .to_string(),
        );
    }

    warnings
}

/// Whether the invitation can ask for any package now, as `package:grant` would take it.
pub async fn has_offers(invitation: &Invitation) -> laravel::Result<bool> {
    for package in Package::sold().await? {
        if Entitlement::quote(invitation, &package.snapshot()).await?.is_ok() {
            return Ok(true);
        }
    }

    Ok(false)
}

/// One couple's request for one package, in the dashboard's Arabic.
pub struct Request<'a> {
    /// Where guests open the invitation.
    pub address: &'a str,
    pub package: &'a str,
    /// What is due, as the package panel shows it.
    pub due: &'a str,
    /// Whether it replaces the package the invitation has, for the difference in price.
    pub upgrade: bool,
}

impl Request<'_> {
    pub fn message(&self) -> String {
        let (wish, due) = if self.upgrade {
            ("أرغب في الترقية إلى باقة", "فرق السعر")
        } else {
            ("أرغب في باقة", "السعر")
        };

        format!(
            "السلام عليكم، {wish} «{}» لدعوتي:\n{}\n{due}: {}",
            self.package, self.address, self.due
        )
    }

    fn subject(&self) -> String {
        format!("طلب باقة «{}»", self.package)
    }
}

/// The links a request button and the email beside it open.
#[derive(Debug, Serialize)]
pub struct Links {
    pub whatsapp: Option<String>,
    pub email: Option<String>,
}

/// Percent-encodes everything but the unreserved characters, so spaces are `%20`, as both `wa.me` and mail clients
/// read them, and `&`, `#` and `+` in a name or an address stay part of the text.
fn encoded(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => char::from(byte).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}
