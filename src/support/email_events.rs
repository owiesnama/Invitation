//! Cloudflare Email Service's sending events, read by `mail:bounces` from the Cloudflare Queue they are published to,
//! through the queue's HTTP pull consumer (`POST /accounts/{account_id}/queues/{queue_id}/messages/pull`, then
//! `…/messages/ack`), with the framework's HTTP client. A retention notice that was not delivered is forgotten, so its
//! attachments aren't removed and the next `storage:expire` sends it again; every other event is acknowledged and left,
//! and a message that isn't an event is returned to the queue, for its dead-letter queue.
//! The token is never in a log, an error or `Debug`, requests are logged by host only, and neither an event's
//! payload nor its recipient is ever logged.

use std::fmt;

use laravel::http::client::{self, Response};
use laravel::time::{Timestamp, ToSpan};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::config::services::{CloudflareEmail, CloudflareEmailEvents};
use crate::support::retention;

const PULL: &str = "https://api.cloudflare.com/client/v4/accounts/{account_id}/queues/{queue_id}/messages/pull";
const ACK: &str = "https://api.cloudflare.com/client/v4/accounts/{account_id}/queues/{queue_id}/messages/ack";

/// How long a pull or an acknowledgement waits for Cloudflare's whole answer.
const TIMEOUT_SECONDS: i64 = 10;

/// The most messages Queues gives in one pull.
const BATCH_SIZE: u32 = 100;

/// How long a pulled batch is leased to this run before Queues gives it out again: time enough to handle 100 events.
const VISIBILITY_TIMEOUT_MS: u64 = 120_000;

/// The most batches one run reads, so a run ends well within the scheduler's overlap lock; the rest wait for the next.
const MOST_BATCHES: usize = 20;

/// How long an event that could not be handled waits in the queue before it is given out again.
const RETRY_DELAY_SECONDS: u64 = 300;

/// How much of Cloudflare's explanation of a refusal is kept.
const MESSAGE_LENGTH: usize = 200;

/// The queue, read with the mailer's account and token.
pub struct Queue {
    account_id: String,
    queue_id: String,
    token: String,
}

impl fmt::Debug for Queue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Queue")
            .field("account_id", &self.account_id)
            .field("queue_id", &self.queue_id)
            .field("token", &"[hidden]")
            .finish()
    }
}

impl Queue {
    /// With the application's settings, or the names of those unset.
    pub fn configured() -> Result<Self, Vec<&'static str>> {
        let config = laravel::config();

        Self::new(
            config.section::<CloudflareEmail>(),
            config.section::<CloudflareEmailEvents>(),
        )
    }

    /// Needs the account, the token and the queue.
    pub fn new(email: &CloudflareEmail, events: &CloudflareEmailEvents) -> Result<Self, Vec<&'static str>> {
        match (
            given(&email.account_id),
            given(&email.api_token),
            given(&events.queue_id),
        ) {
            (Some(account_id), Some(token), Some(queue_id)) => Ok(Self {
                account_id: account_id.to_owned(),
                queue_id: queue_id.to_owned(),
                token: token.to_owned(),
            }),
            (account_id, token, queue_id) => Err([
                ("CLOUDFLARE_EMAIL_ACCOUNT_ID", account_id),
                ("CLOUDFLARE_EMAIL_API_TOKEN", token),
                ("CLOUDFLARE_EMAIL_EVENTS_QUEUE_ID", queue_id),
            ]
            .into_iter()
            .filter(|(_, value)| value.is_none())
            .map(|(name, _)| name)
            .collect()),
        }
    }

    async fn post(&self, endpoint: &str, body: Value) -> laravel::Result<Response> {
        Ok(client::post(endpoint)
            .url_parameters([
                ("account_id", self.account_id.as_str()),
                ("queue_id", self.queue_id.as_str()),
            ])
            .token(&self.token)
            .accept_json()
            .json(body)
            .timeout(TIMEOUT_SECONDS.seconds())
            .redact_url()
            .send()
            .await?)
    }

    async fn pull(&self) -> laravel::Result<Vec<Message>> {
        #[derive(Deserialize)]
        struct Answer {
            result: Option<Pulled>,
        }

        #[derive(Deserialize)]
        struct Pulled {
            #[serde(default)]
            messages: Vec<Value>,
        }

        let response = self
            .post(
                PULL,
                json!({ "batch_size": BATCH_SIZE, "visibility_timeout_ms": VISIBILITY_TIMEOUT_MS }),
            )
            .await?;
        refused("pull", &response)?;

        let answer = serde_json::from_slice::<Answer>(response.bytes())
            .map_err(|_| laravel::Error::msg("Cloudflare Queues' answer to the pull couldn't be read"))?;

        Ok(answer
            .result
            .map(|pulled| pulled.messages.iter().map(Message::of).collect())
            .unwrap_or_default())
    }

    async fn acknowledge(&self, acks: &[String], retries: &[String]) -> laravel::Result<()> {
        let body = json!({
            "acks": acks.iter().map(|lease_id| json!({ "lease_id": lease_id })).collect::<Vec<_>>(),
            "retries": retries
                .iter()
                .map(|lease_id| json!({ "lease_id": lease_id, "delay_seconds": RETRY_DELAY_SECONDS }))
                .collect::<Vec<_>>(),
        });
        let response = self.post(ACK, body).await?;

        refused("acknowledgement", &response)
    }
}

/// A message as a pull gives it: its body, the lease that acknowledges it and when it was published. Read field by
/// field, so one odd message never keeps the rest of its batch from being read.
struct Message {
    body: Value,
    lease_id: Option<String>,
    published_at: Option<Timestamp>,
}

impl Message {
    fn of(message: &Value) -> Self {
        let timestamp = &message["timestamp_ms"];
        let ms = timestamp
            .as_i64()
            .or_else(|| timestamp.as_f64().map(|ms| ms as i64))
            .or_else(|| timestamp.as_str()?.trim().parse().ok());

        Self {
            body: message.get("body").cloned().unwrap_or_default(),
            lease_id: message["lease_id"].as_str().map(str::to_owned),
            published_at: ms.and_then(|ms| Timestamp::from_millisecond(ms).ok()),
        }
    }
}

/// An Email Sending event, with only what tells whether a message was delivered.
#[derive(Deserialize)]
struct Event {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    payload: Payload,
}

#[derive(Default, Deserialize)]
struct Payload {
    recipient: Option<String>,
    terminal: Option<bool>,
    bounce: Option<Bounce>,
}

#[derive(Deserialize)]
struct Bounce {
    #[serde(rename = "type")]
    kind: Option<String>,
}

impl Event {
    /// The recipient, when Cloudflare has given up delivering to them: a bounce that is hard or final (a soft one
    /// while retries are pending is `deferred`, or not terminal), or a message that failed or was rejected, as for a
    /// suppressed address. Delivered, deferred and complained events, and any other, are none.
    fn undelivered_to(&self) -> Option<&str> {
        let payload = &self.payload;
        let given_up = match self.kind.as_str() {
            "cf.email.sending.message.bounced" => {
                payload.terminal == Some(true)
                    || payload
                        .bounce
                        .as_ref()
                        .and_then(|bounce| bounce.kind.as_deref())
                        .is_some_and(|kind| kind.eq_ignore_ascii_case("hard"))
            }
            "cf.email.sending.message.failed" | "cf.email.sending.message.rejected" => payload.terminal != Some(false),
            _ => false,
        };

        given_up
            .then_some(payload.recipient.as_deref())
            .flatten()
            .map(str::trim)
            .filter(|recipient| !recipient.is_empty())
    }
}

/// The event a message holds. Queues gives a body published as JSON base64-encoded, and one published as text as it
/// is; none when it is neither, or isn't an event.
fn event_of(body: &Value) -> Option<Event> {
    let value = match body {
        Value::String(text) if text.trim_start().starts_with('{') => serde_json::from_str(text).ok()?,
        Value::String(text) => serde_json::from_slice(&base64(text)?).ok()?,
        Value::Object(_) => body.clone(),
        _ => return None,
    };

    serde_json::from_value(value).ok()
}

/// Standard base64, padded or not.
fn base64(text: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(text.len() * 3 / 4);
    let (mut buffer, mut bits) = (0_u32, 0);

    for character in text.trim().trim_end_matches('=').bytes() {
        let value = match character {
            b'A'..=b'Z' => character - b'A',
            b'a'..=b'z' => character - b'a' + 26,
            b'0'..=b'9' => character - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        buffer = ((buffer << 6) | u32::from(value)) & 0xffff;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push(u8::try_from((buffer >> bits) & 0xff).ok()?);
        }
    }

    Some(bytes)
}

/// What a run of [`read_events`] did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Read {
    pub events: usize,
    /// Events of a message Cloudflare gave up delivering, to anyone.
    pub undelivered: usize,
    /// The invitations whose retention notice was forgotten.
    pub forgotten: Vec<u64>,
    /// Messages that weren't an event, returned to the queue until Queues moves them to the dead-letter queue.
    pub unreadable: usize,
    /// Events that could not be handled, returned to the queue to be read again.
    pub retried: usize,
}

/// Reads the queue's events batch by batch until it is empty, or for at most 20 batches, and acknowledges each batch
/// once every event in it is handled. An event whose handling failed, and a message that isn't an event, is returned
/// to the queue, and the run stops there; once Queues has given one out as often as the queue's retries allow, it
/// moves it to the dead-letter queue. A failed pull or acknowledgement fails the run; an unacknowledged event is given out again once its lease
/// ends, and handling it again changes nothing.
pub async fn read_events(queue: &Queue) -> laravel::Result<Read> {
    let mut read = Read::default();

    for _ in 0..MOST_BATCHES {
        let batch = queue.pull().await?;
        if batch.is_empty() {
            break;
        }
        let (mut acks, mut retries) = (Vec::new(), Vec::new());
        for message in batch {
            let Some(lease_id) = message.lease_id.clone() else {
                tracing::warn!(
                    "A message in the email events queue has no lease; Queues gives it out again once its lease ends."
                );
                read.unreadable += 1;
                continue;
            };
            match handle(&message, &mut read).await {
                Ok(true) => acks.push(lease_id),
                Ok(false) => {
                    tracing::warn!(
                        "A message in the email events queue isn't an email event; it is returned to the queue, \
                         which moves it to the dead-letter queue after its last retry."
                    );
                    read.unreadable += 1;
                    retries.push(lease_id);
                }
                Err(error) => {
                    tracing::warn!(
                        "An email event could not be handled ({error}); it is returned to the queue to be read again."
                    );
                    read.retried += 1;
                    retries.push(lease_id);
                }
            }
        }
        queue.acknowledge(&acks, &retries).await?;
        if !retries.is_empty() {
            break;
        }
    }

    Ok(read)
}

/// Whether the message was an event, handled; a message that isn't one is left for the caller to return.
async fn handle(message: &Message, read: &mut Read) -> laravel::Result<bool> {
    let Some(event) = event_of(&message.body) else {
        return Ok(false);
    };
    read.events += 1;
    let Some(recipient) = event.undelivered_to() else {
        return Ok(true);
    };
    read.undelivered += 1;
    let published_at = message.published_at.unwrap_or_else(|| laravel::now().timestamp());

    for id in retention::forget_undelivered_notice(recipient, published_at).await? {
        tracing::info!(
            "The notice that invitation {id}'s attachments will be removed was not delivered; it is forgotten, so \
             nothing is removed and the next storage:expire sends it again."
        );
        read.forgotten.push(id);
    }

    Ok(true)
}

/// Cloudflare's refusal of a pull or an acknowledgement, with the status and its error codes and messages.
fn refused(what: &str, response: &Response) -> laravel::Result<()> {
    #[derive(Deserialize)]
    struct Answer {
        success: Option<bool>,
        #[serde(default)]
        errors: Vec<Failure>,
    }

    #[derive(Deserialize)]
    struct Failure {
        code: Option<i64>,
        #[serde(default)]
        message: String,
    }

    let answer = serde_json::from_slice::<Answer>(response.bytes()).ok();
    if response.successful() && answer.as_ref().is_none_or(|answer| answer.success != Some(false)) {
        return Ok(());
    }

    let mut message = format!(
        "Cloudflare Queues refused the {what} with HTTP {}",
        response.status().as_u16()
    );
    let errors = answer
        .map(|answer| {
            answer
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
    if !errors.is_empty() {
        message.push_str(": ");
        message.extend(errors.chars().take(MESSAGE_LENGTH));
    }

    Err(laravel::Error::msg(message))
}

fn given(value: &Option<String>) -> Option<&str> {
    value.as_deref().map(str::trim).filter(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_is_read_padded_or_not() {
        assert_eq!(base64("eyJhIjoxfQ==").as_deref(), Some(br#"{"a":1}"#.as_slice()));
        assert_eq!(base64("eyJhIjoxfQ").as_deref(), Some(br#"{"a":1}"#.as_slice()));
        assert_eq!(base64("not base64!"), None);
    }

    #[test]
    fn only_a_message_given_up_on_is_undelivered() {
        let event = |kind: &str, terminal: bool, bounce: &str| {
            event_of(&json!({
                "type": kind,
                "payload": { "recipient": "couple@example.com", "terminal": terminal, "bounce": { "type": bounce } },
            }))
            .expect("an event")
        };

        assert!(
            event("cf.email.sending.message.bounced", true, "hard")
                .undelivered_to()
                .is_some()
        );
        assert!(
            event("cf.email.sending.message.bounced", true, "soft")
                .undelivered_to()
                .is_some()
        );
        assert!(
            event("cf.email.sending.message.bounced", false, "soft")
                .undelivered_to()
                .is_none()
        );
        assert!(
            event("cf.email.sending.message.rejected", true, "")
                .undelivered_to()
                .is_some()
        );
        assert!(
            event("cf.email.sending.message.deferred", false, "soft")
                .undelivered_to()
                .is_none()
        );
        assert!(
            event("cf.email.sending.message.delivered", true, "")
                .undelivered_to()
                .is_none()
        );
        assert!(
            event("cf.email.sending.message.complained", true, "")
                .undelivered_to()
                .is_none()
        );
    }
}
