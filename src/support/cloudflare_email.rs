//! The `cloudflare` mailer: email sent through Cloudflare Email Service's REST API,
//! `POST /accounts/{account_id}/email/sending/send`, with the framework's HTTP client. The API token is sent as a
//! bearer token and is never in a log, an error or `Debug`; the request's URL, which holds the account, is logged by
//! host only, and no error repeats the email or Cloudflare's whole answer.

use std::fmt;

use laravel::config::mail::{Mail, MailerConfig};
use laravel::config::queue::{ConnectionConfig, Queue};
use laravel::http::client::{self, Response};
use laravel::mail::{Address, Email, SentMessage, Transport};
use laravel::queue::Refused;
use laravel::time::ToSpan;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::config::services::CloudflareEmail;

/// The mailer's name and its driver's, as `MAIL_MAILER` selects it.
pub const DRIVER: &str = "cloudflare";

const ENDPOINT: &str = "https://api.cloudflare.com/client/v4/accounts/{account_id}/email/sending/send";

/// How long a send waits for Cloudflare's whole answer; a queued email is then tried again.
const TIMEOUT_SECONDS: i64 = 10;

/// The most addresses Cloudflare takes across `to`, `cc` and `bcc`.
pub const RECIPIENT_LIMIT: usize = 50;

/// How much of Cloudflare's explanation of a refusal is kept.
const MESSAGE_LENGTH: usize = 200;

/// Sends with one account's API token.
pub struct CloudflareTransport {
    account_id: String,
    token: String,
}

impl fmt::Debug for CloudflareTransport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("CloudflareTransport")
            .field("account_id", &self.account_id)
            .field("token", &"[hidden]")
            .finish()
    }
}

impl CloudflareTransport {
    /// Needs both settings; without one, every send fails naming what is unset.
    pub fn new(settings: &CloudflareEmail) -> laravel::Result<Self> {
        match (given(&settings.account_id), given(&settings.api_token)) {
            (Some(account_id), Some(token)) => Ok(Self {
                account_id: account_id.to_owned(),
                token: token.to_owned(),
            }),
            _ => Err(laravel::Error::msg(format!(
                "the Cloudflare mailer isn't configured: {} unset",
                missing(settings).join(", ")
            ))),
        }
    }
}

impl Transport for CloudflareTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let body = payload(email)?;

        let response = client::post(ENDPOINT)
            .url_parameters([("account_id", self.account_id.as_str())])
            .token(&self.token)
            .accept_json()
            .json(body)
            .timeout(TIMEOUT_SECONDS.seconds())
            .redact_url()
            .send()
            .await?;
        if !response.successful() {
            return Err(refusal(&response));
        }

        // A 200 is Cloudflare's acceptance: an answer it doesn't fully describe is still sent, so a retry never sends
        // the email twice. Only a refusal it states in the body, or no recipient left to deliver to, fails it.
        let answer = serde_json::from_slice::<Answer>(response.bytes()).ok();
        if answer.as_ref().is_some_and(|answer| answer.success == Some(false)) {
            return Err(Refused::new("Cloudflare answered HTTP 200 with success false").into());
        }
        let sent = answer.and_then(|answer| answer.result).unwrap_or_default();
        let undelivered = sent.permanent_bounces.len() + sent.suppressed_recipients.len();
        if sent.delivered.is_empty() && sent.queued.is_empty() && undelivered > 0 {
            return Err(Refused::new(format!(
                "Cloudflare delivered the email to no recipient: {} bounced permanently and {} are suppressed",
                sent.permanent_bounces.len(),
                sent.suppressed_recipients.len()
            ))
            .into());
        }

        Ok(sent.message_id.map(SentMessage::new).unwrap_or_default())
    }
}

#[derive(Deserialize)]
struct Answer {
    success: Option<bool>,
    result: Option<Sent>,
}

/// Each list holds addresses, which are only counted.
#[derive(Default, Deserialize)]
struct Sent {
    message_id: Option<String>,
    #[serde(default)]
    delivered: Vec<String>,
    #[serde(default)]
    queued: Vec<String>,
    #[serde(default)]
    permanent_bounces: Vec<String>,
    #[serde(default)]
    suppressed_recipients: Vec<String>,
}

/// The request's JSON. What Cloudflare can't take is refused here, before anything is sent: attachments, more than
/// one reply-to address, or more than 50 recipients. Tags are the provider's metadata, which Cloudflare has none of.
pub fn payload(email: &Email) -> laravel::Result<Value> {
    let recipients = email.to().len() + email.cc().len() + email.bcc().len();
    if recipients > RECIPIENT_LIMIT {
        return Err(Refused::new(format!(
            "Cloudflare takes at most {RECIPIENT_LIMIT} recipients, and the email has {recipients}"
        ))
        .into());
    }
    if !email.attachments().is_empty() {
        return Err(Refused::new("the Cloudflare mailer sends no attachments").into());
    }
    if email.reply_to().len() > 1 {
        return Err(Refused::new("Cloudflare takes one reply-to address").into());
    }

    let mut body = json!({
        "from": address(email.from()),
        "subject": email.subject(),
    });
    for (field, list) in [("to", email.to()), ("cc", email.cc()), ("bcc", email.bcc())] {
        if !list.is_empty() {
            body[field] = list.iter().map(address).collect();
        }
    }
    if let Some(reply_to) = email.reply_to().first() {
        body["reply_to"] = address(reply_to);
    }
    if let Some(html) = email.html() {
        body["html"] = html.into();
    }
    if let Some(text) = email.text() {
        body["text"] = text.into();
    }
    if !email.headers().is_empty() {
        body["headers"] = email
            .headers()
            .iter()
            .map(|(name, value)| (name.clone(), Value::from(value.as_str())))
            .collect::<Map<_, _>>()
            .into();
    }

    Ok(body)
}

fn address(address: &Address) -> Value {
    match address.name().filter(|name| !name.is_empty()) {
        Some(name) => json!({ "address": address.email(), "name": name }),
        None => json!({ "address": address.email() }),
    }
}

/// Cloudflare's refusal, with the status and its error codes and messages. A timeout, a conflict (Email Sending
/// still being set up), the daily limit or an outage is tried again; any other refusal isn't, since sending again
/// would be refused the same way.
fn refusal(response: &Response) -> laravel::Error {
    #[derive(Deserialize)]
    struct Failed {
        #[serde(default)]
        errors: Vec<Failure>,
    }

    #[derive(Deserialize)]
    struct Failure {
        code: Option<i64>,
        #[serde(default)]
        message: String,
    }

    let status = response.status().as_u16();
    let errors = serde_json::from_slice::<Failed>(response.bytes())
        .map(|failed| {
            failed
                .errors
                .iter()
                .take(3)
                .map(|error| match error.code {
                    Some(code) => format!("{code} {}", error.message).trim_end().to_owned(),
                    None => error.message.clone(),
                })
                .collect::<Vec<_>>()
                .join("; ")
        })
        .unwrap_or_default();
    let mut message = format!("Cloudflare refused the email with HTTP {status}");
    if !errors.is_empty() {
        message.push_str(": ");
        message.extend(errors.chars().take(MESSAGE_LENGTH));
    }

    match status {
        408 | 409 | 429 => laravel::Error::msg(message),
        400..=499 => Refused::new(message).into(),
        _ => laravel::Error::msg(message),
    }
}

/// The settings the mailer needs that are unset, by name.
pub fn missing(settings: &CloudflareEmail) -> Vec<&'static str> {
    [
        ("CLOUDFLARE_EMAIL_ACCOUNT_ID", &settings.account_id),
        ("CLOUDFLARE_EMAIL_API_TOKEN", &settings.api_token),
    ]
    .into_iter()
    .filter(|(_, value)| given(value).is_none())
    .map(|(name, _)| name)
    .collect()
}

/// What the startup log says about email while the `cloudflare` mailer is chosen: the settings it needs that are unset,
/// named but never with their values; a sender still the framework's placeholder; and mail sent on a `sync` queue
/// connection, where each email is sent while the request waits and one that fails is never tried again.
pub fn startup_warnings(mail: &Mail, queue: &Queue, settings: &CloudflareEmail) -> Vec<String> {
    let chosen = matches!(
        mail.mailers.get(&mail.default),
        Some(MailerConfig::Custom(custom)) if custom.driver.eq_ignore_ascii_case(DRIVER)
    );
    if !chosen {
        return Vec::new();
    }

    let mut warnings = Vec::new();
    let missing = missing(settings);
    if !missing.is_empty() {
        warnings.push(format!(
            "MAIL_MAILER is `cloudflare`, and {} {} unset, so no email can be sent.",
            missing.join(", "),
            if missing.len() == 1 { "is" } else { "are" }
        ));
    }
    if mail.from.email() == Mail::default().from.email() {
        warnings.push(format!(
            "MAIL_FROM_ADDRESS is unset, so email is sent from {}, which Cloudflare refuses: set it to an address at \
             the sending domain.",
            mail.from.email()
        ));
    }
    let connection = mail.queue_connection.as_deref().unwrap_or(&queue.default);
    if matches!(queue.connections.get(connection), Some(ConnectionConfig::Sync)) {
        warnings.push(format!(
            "Mail is sent on the `sync` queue connection `{connection}`, so each email is sent while its request \
             waits, up to {TIMEOUT_SECONDS} seconds, and one that fails is only logged, never tried again: run a \
             queue worker."
        ));
    }

    warnings
}

fn given(value: &Option<String>) -> Option<&str> {
    value.as_deref().map(str::trim).filter(|value| !value.is_empty())
}
