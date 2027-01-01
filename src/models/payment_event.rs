use laravel::model::model;
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// What receiving an event from Paddle did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PaymentEventOutcome {
    Applied,
    /// A type that changes nothing here.
    Ignored,
    /// Older than what its order already says.
    Stale,
    /// It needs the operator, such as one for a transaction no order has.
    Problem,
}

/// An event received from Paddle, kept once by its id so a repeat does nothing. Only ids and the type are kept,
/// never the payload, which holds the buyer's details; rows go after a year.
#[model]
pub struct PaymentEvent {
    pub id: u64,
    /// Paddle's id for the event, such as `evt_…`.
    pub paddle_event_id: String,
    /// Such as `transaction.paid`.
    pub event_type: String,
    pub occurred_at: Timestamp,
    /// The order it applied to; unset for none, or once the order's row is gone.
    pub order_id: Option<u64>,
    pub outcome: PaymentEventOutcome,
    pub created_at: Timestamp,
}
