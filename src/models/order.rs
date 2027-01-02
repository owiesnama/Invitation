use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{EntitlementEnd, Invitation, Limits, Snapshot};
use crate::support::hosts::Hosts;
use crate::support::money::Unit;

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
