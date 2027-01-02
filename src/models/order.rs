use laravel::db;
use laravel::model::{Faker, IntoCreate, create, factory, model, update};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{
    Entitlement, EntitlementEnd, EntitlementSource, Invitation, Limits, PaymentEventOutcome, Quote, Snapshot,
};
use crate::support::hosts::Hosts;
use crate::support::money::Unit;
use crate::support::paddle::{Adjustment, AdjustmentAction, AdjustmentStatus, Transaction, TransactionStatus};

/// Where an order is. Statuses only move forward (`Order::may_become`), so a late or repeated event from Paddle never
/// undoes a later one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    /// Waiting for the payment.
    Pending,
    /// A payment was tried and didn't go through; it can be tried again on the same transaction.
    Failed,
    /// Stopped before it was paid.
    Cancelled,
    /// Paid, whether or not its package could be activated.
    Paid,
    /// Refunded in full, or charged back.
    Refunded,
}

impl OrderStatus {
    pub const ALL: [Self; 5] = [Self::Pending, Self::Failed, Self::Cancelled, Self::Paid, Self::Refunded];
    /// The statuses an invitation has at most one order in, as the partial unique index `orders_open` keeps.
    pub const OPEN: [Self; 2] = [Self::Pending, Self::Failed];

    /// How far along it is: an order moves only to a higher rank, or between the two open statuses.
    pub fn rank(self) -> u8 {
        match self {
            Self::Pending | Self::Failed => 0,
            Self::Cancelled => 1,
            Self::Paid => 2,
            Self::Refunded => 3,
        }
    }

    pub fn is_open(self) -> bool {
        Self::OPEN.contains(&self)
    }
}

/// Why an order needs the operator. A refund waiting too long is read from `refund_requested_at`, and an event for
/// no order is kept on its `payment_events` row, so neither is stored here.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OrderProblem {
    /// Paddle's transaction isn't the item, quantity or unit price the server set.
    Items,
    /// Paid, and its package couldn't be activated.
    NotActivated,
    /// Paid on a transaction the order had cancelled.
    PaidAfterCancel,
    /// Refunded after its package had ended or been replaced, so nothing was ended.
    RefundOfReplaced,
    /// Refunded in a currency other than the one charged, so the amount can't be compared with what was charged.
    RefundCurrency,
    Chargeback,
    ChargebackReverse,
}

/// One attempt to pay for a package for an invitation, with the quote it was made for. It outlives the invitation
/// and the account, whose ids are then unset, so a later refund or chargeback still finds it.
#[model]
pub struct Order {
    pub id: u64,
    pub user_id: Option<u64>,
    pub invitation_id: Option<u64>,
    /// Where guests open the invitation (`Hosts::invitation_url`) as it was when the order was made, kept after the
    /// invitation is deleted.
    pub invitation_address: String,
    pub package_id: u64,
    /// The package as it is bought: activation uses this, never the package as it is by then.
    pub snapshot: Snapshot,
    /// What is due, in US cents: the full price, or the difference for an upgrade.
    pub due: u64,
    /// The entitlement the quote replaces, and why that one ends (`upgraded` or `lapsed`).
    pub replaces_id: Option<u64>,
    pub replaces_reason: Option<EntitlementEnd>,
    /// For an upgrade, the first start its period still counts from; a new period starts at activation.
    pub starts_at: Option<Timestamp>,
    /// How many days its period lasts, or no end.
    pub days: Option<u32>,
    /// What Paddle is asked to charge, in the smallest unit of `charged_currency`: `due`, in US dollars.
    pub charged_amount: u64,
    pub charged_currency: String,
    /// What Paddle reports the buyer paid, tax and its own conversion included, for showing only.
    pub paddle_total: Option<u64>,
    pub paddle_tax: Option<u64>,
    pub paddle_currency: Option<String>,
    pub paddle_transaction_id: Option<String>,
    /// The catalog price its transaction was created with (`PaddlePrice::sold_for`), or none for a one-off price.
    pub paddle_price_id: Option<String>,
    pub status: OrderStatus,
    /// When the Paddle event or reading that set the status happened, to put events in order.
    pub status_at: Timestamp,
    /// The entitlement it activated; unset if that one's row is deleted, while `activated_at` stays.
    pub entitlement_id: Option<u64>,
    pub activated_at: Option<Timestamp>,
    /// Refunded so far, in the charged currency's units, as Paddle reports it.
    pub refunded_charged: u64,
    pub refund_requested_at: Option<Timestamp>,
    pub problem: Option<OrderProblem>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Order {
    /// Whether an event that happened at `occurred_at` may move the order to `next`: to a later status, or between
    /// the two open ones when it happened after the one that set the status. Anything else is stale.
    pub fn may_become(&self, next: OrderStatus, occurred_at: Timestamp) -> bool {
        let (rank, next_rank) = (self.status.rank(), next.rank());

        next_rank > rank || (rank == 0 && next_rank == 0 && next != self.status && occurred_at > self.status_at)
    }

    /// The order `transaction` was created for: the one that holds its id, and that its `custom_data` names too.
    pub async fn of(transaction: &Transaction) -> laravel::Result<Option<Self>> {
        let order = Self::query()
            .filter(Self::paddle_transaction_id.eq(transaction.id.as_str()))
            .first()
            .await?;

        Ok(order.filter(|order| transaction.order_id() == Some(order.id)))
    }

    /// Applies what Paddle's API says of the order's transaction, as read at `at`: it is paid, and its package
    /// activated once; cancelled; or still open, with its last payment failed when `payment_failed`. Never given a
    /// webhook's own payload. An older or repeated reading is `Stale` and changes nothing.
    pub async fn apply(
        &mut self,
        transaction: &Transaction,
        payment_failed: bool,
        at: Timestamp,
    ) -> laravel::Result<PaymentEventOutcome> {
        let next = match transaction.status {
            TransactionStatus::Paid | TransactionStatus::Completed => OrderStatus::Paid,
            TransactionStatus::Canceled => OrderStatus::Cancelled,
            TransactionStatus::Draft | TransactionStatus::Ready if payment_failed => OrderStatus::Failed,
            TransactionStatus::Draft | TransactionStatus::Ready => OrderStatus::Pending,
            _ => return Ok(PaymentEventOutcome::Ignored),
        };
        if !self.may_become(next, at) {
            return Ok(PaymentEventOutcome::Stale);
        }
        let was_cancelled = self.status == OrderStatus::Cancelled;

        db::transaction(async |_tx| {
            if !self.move_to(next, at).await? {
                return Ok(PaymentEventOutcome::Stale);
            }
            if next != OrderStatus::Paid {
                return Ok(PaymentEventOutcome::Applied);
            }

            self.paid(transaction, was_cancelled).await
        })
        .await
    }

    /// Stops an open order, as its owner or a newer order asks; Paddle's transaction is the caller's to cancel.
    pub async fn cancel(&mut self) -> laravel::Result<bool> {
        self.move_to(OrderStatus::Cancelled, laravel::now().timestamp()).await
    }

    /// The invitation's order that is still waiting to be paid, if it has one.
    pub async fn open_for(invitation: &Invitation) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::invitation_id.eq(invitation.id))
            .filter(Self::status.is_in(OrderStatus::OPEN))
            .first()
            .await
    }

    /// Changes the status only if the row still has one that may become `next`, so of two requests at once only the
    /// first changes it, and so only one activates.
    async fn move_to(&mut self, next: OrderStatus, at: Timestamp) -> laravel::Result<bool> {
        let from: Vec<OrderStatus> = OrderStatus::ALL
            .into_iter()
            .filter(|status| status.rank() < next.rank() || (status.rank() == 0 && next.rank() == 0 && *status != next))
            .collect();
        let changed = update!(Self::query().filter(Self::id.eq(self.id)).filter(Self::status.is_in(from)) {
            status: next,
            status_at: at,
        })
        .await?;
        if changed == 1 {
            self.status = next;
            self.status_at = at;
        }

        Ok(changed == 1)
    }

    /// Keeps what the buyer paid and activates the package, unless the transaction isn't what the order asked for.
    async fn paid(&mut self, transaction: &Transaction, was_cancelled: bool) -> laravel::Result<PaymentEventOutcome> {
        if let Some(details) = &transaction.details {
            let totals = &details.totals;
            update!(self {
                paddle_total: Some(totals.total),
                paddle_tax: Some(totals.tax),
                paddle_currency: Some(totals.currency_code.clone()),
            })
            .await?;
        }
        if !self.is_sold_by(transaction) {
            tracing::warn!(
                "Order {} is paid, and Paddle's {} isn't what it asked for; not activated",
                self.id,
                transaction.id
            );
            update!(self {
                problem: Some(OrderProblem::Items)
            })
            .await?;

            return Ok(PaymentEventOutcome::Problem);
        }

        let problem = match self.activate(&transaction.id).await? {
            Some(entitlement) => {
                update!(self {
                    entitlement_id: Some(entitlement.id),
                    activated_at: Some(laravel::now().timestamp()),
                })
                .await?;
                was_cancelled.then_some(OrderProblem::PaidAfterCancel)
            }
            None if was_cancelled => Some(OrderProblem::PaidAfterCancel),
            None => Some(OrderProblem::NotActivated),
        };
        let Some(problem) = problem else {
            return Ok(PaymentEventOutcome::Applied);
        };
        tracing::warn!("Order {} is paid and needs the operator: {problem:?}", self.id);
        update!(self { problem: Some(problem) }).await?;

        Ok(PaymentEventOutcome::Problem)
    }

    /// Whether the transaction holds exactly what was asked for: one item, once, at the order's charged price, by the
    /// catalog price it was created with if it had one. Its total may differ, through tax or Paddle's conversion.
    fn is_sold_by(&self, transaction: &Transaction) -> bool {
        let [item] = transaction.items.as_slice() else {
            return false;
        };
        let price = &item.price;

        item.quantity == 1
            && price.unit_price.amount == self.charged_amount
            && price.unit_price.currency_code == self.charged_currency
            && self
                .paddle_price_id
                .as_ref()
                .is_none_or(|id| price.id.as_ref() == Some(id))
    }

    /// Grants the order's own snapshot as it was quoted, or nothing if the invitation is gone or the quote no longer
    /// holds: another package in between, the period over, or what it replaces gone.
    async fn activate(&self, transaction_id: &str) -> laravel::Result<Option<Entitlement>> {
        let invitation = match self.invitation_id {
            Some(id) => Invitation::find(id).await?,
            None => None,
        };
        let Some(mut invitation) = invitation else {
            return Ok(None);
        };
        let replaces = match (self.replaces_id, self.replaces_reason) {
            (None, _) => None,
            (Some(id), Some(reason)) => match Entitlement::find(id).await? {
                Some(replaced) => Some((replaced, reason)),
                None => return Ok(None),
            },
            (Some(_), None) => return Ok(None),
        };
        let quoted = Quote {
            due: self.due,
            replaces,
            starts: laravel::now().timestamp(),
            expires_at: None,
        };
        let note = format!("Order {}, Paddle {transaction_id}", self.id);

        Ok(Entitlement::grant_as_quoted(
            &mut invitation,
            self.package_id,
            &self.snapshot,
            self.due,
            EntitlementSource::Order,
            &note,
            &quoted,
        )
        .await?
        .ok())
    }

    /// Applies every adjustment Paddle lists for the order's transaction: the approved refunds and chargebacks are
    /// what was refunded. A refund in full, or a chargeback, makes the order refunded and ends the package it
    /// activated, only while that one is still the invitation's; a partial refund is recorded and ends nothing.
    pub async fn apply_adjustments(&mut self, adjustments: &[Adjustment]) -> laravel::Result<PaymentEventOutcome> {
        let approved = |action: AdjustmentAction| {
            adjustments.iter().filter(move |adjustment| {
                adjustment.status == AdjustmentStatus::Approved && adjustment.action == action
            })
        };
        let taken_back: Vec<&Adjustment> = approved(AdjustmentAction::Refund)
            .chain(approved(AdjustmentAction::Chargeback))
            .collect();
        let reversed = approved(AdjustmentAction::ChargebackReverse).count() > 0;
        if taken_back.is_empty() && !reversed {
            return Ok(PaymentEventOutcome::Ignored);
        }
        if self.status.rank() < OrderStatus::Paid.rank() {
            return Ok(PaymentEventOutcome::Stale);
        }

        let charged_back = approved(AdjustmentAction::Chargeback).count() > 0;
        let (same, other): (Vec<&Adjustment>, Vec<&Adjustment>) = taken_back
            .iter()
            .partition(|adjustment| adjustment.totals.currency_code == self.charged_currency);
        let refunded: u64 = same.iter().map(|adjustment| adjustment.totals.total).sum();
        let in_full = charged_back || refunded >= self.charged_amount;
        let at = adjustments
            .iter()
            .map(|adjustment| adjustment.updated_at)
            .max()
            .unwrap_or_else(|| laravel::now().timestamp());
        let before = (self.status, self.refunded_charged, self.problem);

        db::transaction(async |_tx| {
            let mut problem = self.problem;
            if in_full && self.move_to(OrderStatus::Refunded, at).await? {
                problem = match self.end_what_it_activated().await? {
                    Some(false) => Some(OrderProblem::RefundOfReplaced),
                    _ => None,
                };
            }
            if !other.is_empty() {
                problem = Some(OrderProblem::RefundCurrency);
            }
            if charged_back {
                problem = Some(OrderProblem::Chargeback);
            }
            if reversed {
                problem = Some(OrderProblem::ChargebackReverse);
            }
            update!(self {
                refunded_charged: refunded,
                problem,
            })
            .await?;

            Ok(())
        })
        .await?;

        Ok(match (self.status, self.refunded_charged, self.problem) {
            after if after == before => PaymentEventOutcome::Stale,
            (_, _, problem) if problem.is_some() && problem != before.2 => {
                tracing::warn!("Order {} needs the operator: {problem:?}", self.id);
                PaymentEventOutcome::Problem
            }
            _ => PaymentEventOutcome::Applied,
        })
    }

    /// Ends the entitlement the order activated, as refunded: whether it did, or `None` if the order activated none.
    async fn end_what_it_activated(&self) -> laravel::Result<Option<bool>> {
        if self.activated_at.is_none() {
            return Ok(None);
        }
        let invitation = match self.invitation_id {
            Some(id) => Invitation::find(id).await?,
            None => None,
        };
        let (Some(mut invitation), Some(entitlement)) = (invitation, self.entitlement_id) else {
            return Ok(Some(false));
        };
        let note = format!("Order {} refunded", self.id);

        Entitlement::end_by_id(&mut invitation, entitlement, EntitlementEnd::Refunded, &note)
            .await
            .map(Some)
    }
}

#[factory(Order)]
pub struct OrderFactory;

impl OrderFactory {
    /// A pending order for Basic, for no invitation until `for_invitation` gives it one.
    fn definition(fake: &mut Faker) -> impl IntoCreate<Order> {
        create!(Order {
            invitation_address: format!("https://{}.example.test", fake.unique().slug()),
            // Basic, the first package the migrations sell.
            package_id: 1u64,
            snapshot: (Snapshot {
                slug: "basic".into(),
                name_ar: "أساسية".into(),
                name_en: "Basic".into(),
                price: 500,
                currency: Unit::Usd,
                limits: Limits::default(),
            }),
            due: 500u64,
            charged_amount: 500u64,
            charged_currency: Unit::Usd.code(),
            status: OrderStatus::Pending,
            status_at: laravel::now(),
            refunded_charged: 0u64,
        })
    }

    /// Made by the invitation's owner, for the invitation at its address.
    pub fn for_invitation(self, invitation: &Invitation) -> Self {
        let (user, id) = (invitation.user_id, invitation.id);
        let address = Hosts::current().invitation_url(invitation);

        self.state(move |order, _| {
            order
                .user_id(Some(user))
                .invitation_id(Some(id))
                .invitation_address(&address)
        })
    }

    pub fn status(self, status: OrderStatus) -> Self {
        self.state(move |order, _| order.status(status))
    }
}
