//! Receiving Paddle's events. An event only says which transaction or adjustment to read: everything applied comes
//! from Paddle's API (`Order::apply`, `Order::apply_adjustments`), and each event is kept once by its id, with what
//! it did and never its payload.

use laravel::db;
use laravel::model::create;
use laravel::time::Timestamp;
use serde::Deserialize;

use crate::models::{Order, OrderStatus, PaymentEvent, PaymentEventOutcome};
use crate::support::paddle::{self, Adjustment, Adjustments, Api, Transaction};

/// What is read of an event: its id, its type, when it happened, and the id of what it is about.
#[derive(Debug, Deserialize)]
pub struct Event {
    pub event_id: String,
    pub event_type: String,
    pub occurred_at: Timestamp,
    data: Subject,
}

#[derive(Debug, Deserialize)]
struct Subject {
    id: String,
}

/// What Paddle's API says about an event's subject.
enum Reading {
    Transaction {
        transaction: Transaction,
        payment_failed: bool,
    },
    Adjustments {
        transaction: Transaction,
        adjustments: Vec<Adjustment>,
    },
    /// An adjustment Paddle no longer lists.
    Nothing,
    /// A type that changes nothing here.
    Unused,
}

/// What receiving an event did, or `None` for one received before. An error is Paddle's API not answering: nothing
/// is kept then, so the event's next delivery, or reconciliation, applies it.
pub async fn receive(api: &Api, event: &Event) -> laravel::Result<Result<Option<PaymentEventOutcome>, paddle::Error>> {
    if seen(&event.event_id).await? {
        return Ok(Ok(None));
    }
    let reading = match read(api, event).await {
        Ok(reading) => reading,
        Err(error) => return Ok(Err(error)),
    };

    let kept = db::transaction(async |_tx| {
        let (order, outcome) = apply(event, &reading).await?;
        create!(PaymentEvent {
            paddle_event_id: &event.event_id,
            event_type: &event.event_type,
            occurred_at: event.occurred_at,
            order_id: order,
            outcome,
        })
        .await?;

        Ok(outcome)
    })
    .await;

    match kept {
        // The same event, delivered twice at once: the other request kept it.
        Err(error) if db::is_unique_violation(&error) => Ok(Ok(None)),
        kept => Ok(Ok(Some(kept?))),
    }
}

async fn seen(event_id: &str) -> laravel::Result<bool> {
    PaymentEvent::query()
        .filter(PaymentEvent::paddle_event_id.eq(event_id))
        .exists()
        .await
}

async fn read(api: &Api, event: &Event) -> Result<Reading, paddle::Error> {
    match event.event_type.as_str() {
        "transaction.paid" | "transaction.completed" | "transaction.canceled" | "transaction.payment_failed" => {
            Ok(Reading::Transaction {
                transaction: api.transaction(&event.data.id).await?,
                payment_failed: event.event_type == "transaction.payment_failed",
            })
        }
        "adjustment.created" | "adjustment.updated" => {
            let Some(adjustment) = api.adjustment(&event.data.id).await? else {
                return Ok(Reading::Nothing);
            };

            Ok(Reading::Adjustments {
                transaction: api.transaction(&adjustment.transaction_id).await?,
                adjustments: adjustments_of(api, &adjustment.transaction_id).await?,
            })
        }
        _ => Ok(Reading::Unused),
    }
}

/// Every adjustment of a transaction, page after page.
async fn adjustments_of(api: &Api, transaction_id: &str) -> Result<Vec<Adjustment>, paddle::Error> {
    let mut all: Vec<Adjustment> = Vec::new();
    loop {
        let after = all.last().map(|adjustment| adjustment.id.clone());
        let page = api
            .adjustments(&Adjustments {
                transaction_ids: vec![transaction_id],
                after: after.as_deref(),
                ..Adjustments::default()
            })
            .await?;
        let more = page.has_more && !page.items.is_empty();
        all.extend(page.items);
        if !more {
            return Ok(all);
        }
    }
}

/// The order the reading was applied to, if it has one, and what that did.
async fn apply(event: &Event, reading: &Reading) -> laravel::Result<(Option<u64>, PaymentEventOutcome)> {
    let transaction = match reading {
        Reading::Transaction { transaction, .. } | Reading::Adjustments { transaction, .. } => transaction,
        Reading::Nothing | Reading::Unused => return Ok((None, PaymentEventOutcome::Ignored)),
    };
    let Some(mut order) = Order::of(transaction).await? else {
        tracing::warn!(
            "Paddle's `{}` {} is about {}, which no order has",
            event.event_type,
            event.event_id,
            transaction.id
        );

        return Ok((None, PaymentEventOutcome::Problem));
    };

    let outcome = match reading {
        Reading::Transaction { payment_failed, .. } => {
            order.apply(transaction, *payment_failed, event.occurred_at).await?
        }
        Reading::Adjustments { adjustments, .. } => {
            // A refund can be heard of before the payment it refunds.
            if order.status.rank() < OrderStatus::Paid.rank() {
                order.apply(transaction, false, event.occurred_at).await?;
            }
            order.apply_adjustments(adjustments).await?
        }
        Reading::Nothing | Reading::Unused => PaymentEventOutcome::Ignored,
    };

    Ok((Some(order.id), outcome))
}
