//! Asking for a package until checkout exists: a WhatsApp message or an email to the platform naming the invitation,
//! the package and what is due, which the operator answers with how to pay and then grants with `package:grant`.
//! Nothing is stored; the request is the message.

use laravel::config::app::Environment;
use serde::Serialize;

use crate::config::services::Support;

/// Where couples ask for a package, as the configuration gives it.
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

    /// A number that isn't one, or an address without an `@`, counts as unset rather than giving a broken link.
    pub fn of(support: &Support) -> Self {
        let whatsapp = support.whatsapp.as_deref().and_then(|written| {
            let digits: String = written
                .trim()
                .trim_start_matches('+')
                .chars()
                .filter(|character| !matches!(character, ' ' | '-'))
                .collect();

            (8..=15)
                .contains(&digits.len())
                .then_some(digits)
                .filter(|digits| digits.bytes().all(|byte| byte.is_ascii_digit()))
        });
        let email = support
            .email
            .as_deref()
            .map(str::trim)
            .filter(|email| email.contains('@') && !email.contains(char::is_whitespace))
            .map(str::to_string);

        Self { whatsapp, email }
    }

    pub fn is_set(&self) -> bool {
        self.whatsapp.is_some() || self.email.is_some()
    }

    /// The links that send this request, either of them none when its contact isn't set.
    pub fn links(&self, request: &Request) -> Links {
        let text = request.message();

        Links {
            whatsapp: self
                .whatsapp
                .as_ref()
                .map(|number| format!("https://wa.me/{number}?text={}", encoded(&text))),
            email: self.email.as_ref().map(|email| {
                format!(
                    "mailto:{email}?subject={}&body={}",
                    encoded(&request.subject()),
                    encoded(&text)
                )
            }),
        }
    }
}

/// Production can't take a request without a contact, so it says so when it starts.
pub fn startup_warning(environment: &Environment, contact: &Contact) -> Option<&'static str> {
    (environment.is_production() && !contact.is_set()).then_some(
        "Neither SUPPORT_WHATSAPP nor SUPPORT_EMAIL is set to a usable number or address, so couples have no way to \
         ask for a package.",
    )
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

/// Percent-encodes everything but the unreserved characters, so spaces are `%20` and new lines `%0A`, as both
/// `wa.me` and mail clients read them.
fn encoded(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => char::from(byte).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}
