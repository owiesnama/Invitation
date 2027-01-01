//! Paddle's API, the few calls checkout makes with the framework's HTTP client: creating, reading and cancelling an
//! order's transaction, its invoice, and reading and asking for refund adjustments. Only the fields the platform uses
//! are read. The API key is sent as a bearer token and is never in a log, an error or `Debug`; requests are logged by
//! host only. Fields and behaviour not yet seen in a sandbox run are marked in `docs/phases/phase-6.md` as "to
//! confirm in the sandbox run".

use std::fmt;

use laravel::http::client::{self, PendingRequest, Response};
use laravel::time::{Timestamp, ToSpan};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer};
use serde_json::{Value, json};
use url::Url;

use crate::config::services::Paddle;
use crate::models::Order;

/// How long any call waits for Paddle's whole answer. A webhook or the page's confirmation then answers `503`, and
/// Paddle's retry or reconciliation applies the state later.
const TIMEOUT_SECONDS: i64 = 10;

/// The API version every request asks for, so a change to the account's default doesn't change the answers.
const API_VERSION: &str = "1";

/// Prices include the buyer's sales tax, which Paddle takes out of the amount, so the fee the pages state is what is
/// paid. The plan's recommendation, settled at the gate.
pub const TAX_MODE: &str = "internal";

/// The tax category of the product a transaction gives in place of a catalog one. `standard` needs no approval
/// from Paddle.
const TAX_CATEGORY: &str = "standard";

/// Which of Paddle's APIs the settings name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Environment {
    Sandbox,
    Live,
}

impl Environment {
    pub fn named(value: &str) -> Option<Self> {
        match value.trim() {
            "sandbox" => Some(Self::Sandbox),
            "live" => Some(Self::Live),
            _ => None,
        }
    }

    pub fn base_url(self) -> &'static str {
        match self {
            Self::Sandbox => "https://sandbox-api.paddle.com",
            Self::Live => "https://api.paddle.com",
        }
    }
}

/// Why a call to Paddle gave nothing to act on. None holds the key, the request's body or Paddle's whole answer.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("Paddle isn't configured: {} unset or unusable", .0.join(", "))]
    NotConfigured(Vec<&'static str>),
    #[error("Paddle didn't answer within {TIMEOUT_SECONDS} seconds")]
    TimedOut,
    #[error("Paddle couldn't be reached: {0}")]
    Unreachable(String),
    #[error("Paddle refused the request with {status}: {code} {detail}")]
    Refused {
        status: u16,
        /// Paddle's error code, such as `not_found`, or empty when the answer had none.
        code: String,
        detail: String,
    },
    /// With serde's reason, which names the field and where it is, with any quoted value left out.
    #[error("Paddle's answer couldn't be read: {0}")]
    Unreadable(String),
}

/// How much of Paddle's explanation of a refusal is kept.
const DETAIL_LENGTH: usize = 200;

impl From<client::Error> for Error {
    fn from(error: client::Error) -> Self {
        match error {
            error if error.is_timeout() => Self::TimedOut,
            // Its message keeps only the host, since every request redacts its URL.
            error => Self::Unreachable(error.to_string()),
        }
    }
}

impl Error {
    /// serde's message names the field and the position; a value it quotes, which would be Paddle's, is left out.
    fn unreadable(error: &serde_json::Error) -> Self {
        let mut reason = String::new();
        for (index, part) in error.to_string().split('"').enumerate() {
            reason.push_str(if index % 2 == 0 { part } else { "…" });
        }

        Self::Unreadable(reason)
    }

    fn refused(response: &Response) -> Self {
        #[derive(Deserialize)]
        struct Answer {
            error: Failure,
        }

        #[derive(Deserialize)]
        struct Failure {
            #[serde(default)]
            code: String,
            #[serde(default)]
            detail: String,
            /// Which fields of the request were refused, for a validation error.
            #[serde(default)]
            errors: Vec<FieldError>,
        }

        #[derive(Deserialize)]
        struct FieldError {
            #[serde(default)]
            field: String,
            #[serde(default)]
            message: String,
        }

        let failure = serde_json::from_slice::<Answer>(response.bytes())
            .ok()
            .map(|answer| answer.error);
        let (code, detail) = failure.map_or_else(Default::default, |failure| {
            let fields = failure
                .errors
                .iter()
                .take(3)
                .map(|error| format!("; {}: {}", error.field, error.message));

            (
                failure.code,
                std::iter::once(failure.detail).chain(fields).collect::<String>(),
            )
        });

        Self::Refused {
            status: response.status().as_u16(),
            code,
            detail: detail.chars().take(DETAIL_LENGTH).collect(),
        }
    }
}

/// The calls, with the server's key for one environment.
#[derive(Clone)]
pub struct Api {
    environment: Environment,
    key: String,
    product_id: Option<String>,
}

impl fmt::Debug for Api {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Api")
            .field("environment", &self.environment)
            .field("key", &"[hidden]")
            .field("product_id", &self.product_id)
            .finish()
    }
}

impl Api {
    /// With the application's `PADDLE_*` settings.
    pub fn configured() -> Result<Self, Error> {
        Self::new(laravel::config().section::<Paddle>())
    }

    /// Needs the environment and the API key; the product only if prices are given on a catalog one.
    pub fn new(settings: &Paddle) -> Result<Self, Error> {
        let environment = settings.environment.as_deref().and_then(Environment::named);
        let key = settings.api_key.as_deref().map(str::trim).filter(|key| !key.is_empty());

        match (environment, key) {
            (Some(environment), Some(key)) => Ok(Self {
                environment,
                key: key.to_owned(),
                product_id: given(&settings.product_id),
            }),
            (environment, key) => Err(Error::NotConfigured(
                [
                    (environment.is_none(), "PADDLE_ENVIRONMENT"),
                    (key.is_none(), "PADDLE_API_KEY"),
                ]
                .into_iter()
                .filter_map(|(missing, name)| missing.then_some(name))
                .collect(),
            )),
        }
    }

    pub fn environment(&self) -> Environment {
        self.environment
    }

    /// `POST /transactions` for `order`: one item, quantity 1, at the order's charged amount and currency, with a
    /// price given in the request (on `PADDLE_PRODUCT_ID`, or on a product given with it), and `custom_data` holding
    /// the order's id alone. The buyer's email isn't sent: Paddle.js fills it in at checkout.
    pub async fn create_transaction(&self, order: &Order) -> Result<Transaction, Error> {
        let name = item_name(order);
        let mut price = json!({
            "name": name,
            "description": name,
            "unit_price": {
                "amount": order.charged_amount.to_string(),
                "currency_code": order.charged_currency,
            },
            "tax_mode": TAX_MODE,
            "quantity": { "minimum": 1, "maximum": 1 },
        });
        match &self.product_id {
            Some(product_id) => price["product_id"] = json!(product_id),
            None => price["product"] = json!({ "name": name, "tax_category": TAX_CATEGORY }),
        }

        let body = json!({
            "items": [{ "quantity": 1, "price": price }],
            "currency_code": order.charged_currency,
            "custom_data": { "order_id": order.id.to_string() },
        });

        data(self.request().post("/transactions").json(body)).await
    }

    /// `GET /transactions/{id}`: what Paddle holds now, which alone decides what is applied.
    pub async fn transaction(&self, id: &str) -> Result<Transaction, Error> {
        data(self.request().get("/transactions/{id}").url_parameters([("id", id)])).await
    }

    /// `PATCH /transactions/{id}` to `canceled`, for a `draft` or `ready` transaction no one will pay.
    pub async fn cancel_transaction(&self, id: &str) -> Result<Transaction, Error> {
        let request = self.request().patch("/transactions/{id}").url_parameters([("id", id)]);

        data(request.json(json!({ "status": "canceled" }))).await
    }

    /// `GET /transactions/{id}/invoice`: a temporary link to the invoice Paddle issued as the seller.
    pub async fn invoice_url(&self, id: &str) -> Result<String, Error> {
        #[derive(Deserialize)]
        struct Invoice {
            url: String,
        }

        let request = self
            .request()
            .get("/transactions/{id}/invoice")
            .url_parameters([("id", id)]);

        data::<Invoice>(request).await.map(|invoice| invoice.url)
    }

    /// `GET /adjustments`, one page of those `filter` asks for, in the order of their ids, so `after` pages through
    /// them.
    pub async fn adjustments(&self, filter: &Adjustments<'_>) -> Result<Page<Adjustment>, Error> {
        let list: List<Adjustment> = answer(self.request().get("/adjustments").query(filter.query())).await?;

        Ok(Page {
            items: list.data,
            has_more: list.meta.pagination.has_more,
        })
    }

    /// One adjustment by its id, as an adjustment event names it, read through the list.
    pub async fn adjustment(&self, id: &str) -> Result<Option<Adjustment>, Error> {
        let filter = Adjustments {
            ids: vec![id],
            ..Adjustments::default()
        };

        Ok(self
            .adjustments(&filter)
            .await?
            .items
            .into_iter()
            .find(|adjustment| adjustment.id == id))
    }

    /// `POST /adjustments` with `action: refund`, for the whole transaction or part of one of its line items. Paddle
    /// approves it later (the sandbox within minutes), and the approved adjustment is what ends anything.
    pub async fn refund(&self, refund: &Refund<'_>) -> Result<Adjustment, Error> {
        let mut body = json!({
            "action": "refund",
            "transaction_id": refund.transaction_id,
            "reason": refund.reason,
        });
        match refund.of {
            RefundOf::Whole => body["type"] = json!("full"),
            RefundOf::Part { item_id, amount } => {
                body["type"] = json!("partial");
                body["items"] = json!([{ "item_id": item_id, "type": "partial", "amount": amount.to_string() }]);
            }
        }

        data(self.request().post("/adjustments").json(body)).await
    }

    fn request(&self) -> PendingRequest {
        client::base_url(self.environment.base_url())
            .token(&self.key)
            .accept_json()
            .header("Paddle-Version", API_VERSION)
            .timeout(TIMEOUT_SECONDS.seconds())
            .redact_url()
    }
}

fn given(value: &Option<String>) -> Option<String> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

/// «باقة أساسية لدعوة owies-israa.marhab.app · Basic package for owies-israa.marhab.app», shown at checkout and on
/// Paddle's invoice.
fn item_name(order: &Order) -> String {
    let address = Url::parse(&order.invitation_address)
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned))
        .unwrap_or_else(|| order.invitation_address.clone());
    let snapshot = &order.snapshot;

    format!(
        "باقة {} لدعوة {address} · {} package for {address}",
        snapshot.name_ar, snapshot.name_en
    )
}

#[derive(Deserialize)]
struct Answer<T> {
    data: T,
}

/// A list's answer: its pagination is required, so a page never silently reads as the last.
#[derive(Deserialize)]
struct List<T> {
    data: Vec<T>,
    meta: ListMeta,
}

#[derive(Deserialize)]
struct ListMeta {
    pagination: Pagination,
}

#[derive(Deserialize)]
struct Pagination {
    has_more: bool,
}

async fn answer<T: DeserializeOwned>(request: PendingRequest) -> Result<T, Error> {
    let response = request.send().await?;
    if !response.successful() {
        return Err(Error::refused(&response));
    }

    serde_json::from_slice(response.bytes()).map_err(|error| Error::unreadable(&error))
}

async fn data<T: DeserializeOwned>(request: PendingRequest) -> Result<T, Error> {
    answer::<Answer<T>>(request).await.map(|answer| answer.data)
}

/// A transaction's status. `paid` and `completed` both mean the payment was captured.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransactionStatus {
    Draft,
    Ready,
    Billed,
    Paid,
    Completed,
    Canceled,
    PastDue,
    #[serde(other)]
    Other,
}

/// What the platform reads of a transaction: never the buyer's details.
#[derive(Clone, Debug, Deserialize)]
pub struct Transaction {
    pub id: String,
    pub status: TransactionStatus,
    pub currency_code: String,
    #[serde(default)]
    custom_data: Option<Value>,
    pub items: Vec<Item>,
    #[serde(default)]
    pub details: Option<Details>,
    #[serde(default)]
    pub checkout: Option<Checkout>,
    pub updated_at: Timestamp,
}

impl Transaction {
    /// The order it was created for, from `custom_data.order_id`, written as text or as a number.
    pub fn order_id(&self) -> Option<u64> {
        match self.custom_data.as_ref()?.get("order_id")? {
            Value::String(id) => id.parse().ok(),
            id => id.as_u64(),
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Item {
    pub quantity: u32,
    pub price: Price,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Price {
    #[serde(default)]
    pub id: Option<String>,
    pub unit_price: Money,
}

/// An amount in the smallest unit of its currency, which Paddle writes as text.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Money {
    #[serde(deserialize_with = "amount")]
    pub amount: u64,
    pub currency_code: String,
}

/// What Paddle worked out: the totals it charges, its tax and currency included, and the line items a partial
/// refund names.
#[derive(Clone, Debug, Deserialize)]
pub struct Details {
    pub totals: Totals,
    #[serde(default)]
    pub line_items: Vec<LineItem>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Totals {
    #[serde(deserialize_with = "amount")]
    pub total: u64,
    #[serde(deserialize_with = "amount")]
    pub tax: u64,
    pub currency_code: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LineItem {
    pub id: String,
    pub quantity: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Checkout {
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdjustmentAction {
    Refund,
    Chargeback,
    ChargebackReverse,
    ChargebackWarning,
    Credit,
    CreditReverse,
    #[serde(other)]
    Other,
}

impl AdjustmentAction {
    /// Its name in Paddle's API, for a filter; `Other` has none.
    pub fn name(self) -> Option<&'static str> {
        match self {
            Self::Refund => Some("refund"),
            Self::Chargeback => Some("chargeback"),
            Self::ChargebackReverse => Some("chargeback_reverse"),
            Self::ChargebackWarning => Some("chargeback_warning"),
            Self::Credit => Some("credit"),
            Self::CreditReverse => Some("credit_reverse"),
            Self::Other => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdjustmentStatus {
    PendingApproval,
    Approved,
    Rejected,
    Reversed,
    #[serde(other)]
    Other,
}

/// A refund, a chargeback or its reversal on a transaction.
#[derive(Clone, Debug, Deserialize)]
pub struct Adjustment {
    pub id: String,
    pub action: AdjustmentAction,
    pub transaction_id: String,
    pub status: AdjustmentStatus,
    pub totals: AdjustmentTotals,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct AdjustmentTotals {
    #[serde(deserialize_with = "amount")]
    pub total: u64,
    pub currency_code: String,
}

/// Which adjustments to list: by transaction, by id, or after the last one a page held.
#[derive(Clone, Debug, Default)]
pub struct Adjustments<'a> {
    pub transaction_ids: Vec<&'a str>,
    pub ids: Vec<&'a str>,
    pub action: Option<AdjustmentAction>,
    /// The id of the last adjustment of the previous page.
    pub after: Option<&'a str>,
    /// How many a page holds, or Paddle's default.
    pub per_page: Option<u32>,
}

impl Adjustments<'_> {
    fn query(&self) -> Vec<(&'static str, String)> {
        [
            ("transaction_id", self.transaction_ids.join(",")),
            ("id", self.ids.join(",")),
            (
                "action",
                self.action
                    .and_then(AdjustmentAction::name)
                    .unwrap_or_default()
                    .to_owned(),
            ),
            ("after", self.after.unwrap_or_default().to_owned()),
            (
                "per_page",
                self.per_page.map(|count| count.to_string()).unwrap_or_default(),
            ),
            ("order_by", "id[ASC]".to_owned()),
        ]
        .into_iter()
        .filter(|(_, value)| !value.is_empty())
        .collect()
    }
}

/// One page of a list, and whether Paddle has more after its last item.
#[derive(Clone, Debug)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub has_more: bool,
}

/// A refund to ask Paddle for.
#[derive(Clone, Copy, Debug)]
pub struct Refund<'a> {
    pub transaction_id: &'a str,
    /// Why, as the operator wrote it; Paddle keeps it with the adjustment.
    pub reason: &'a str,
    pub of: RefundOf<'a>,
}

#[derive(Clone, Copy, Debug)]
pub enum RefundOf<'a> {
    Whole,
    /// `amount` of a line item (`Details::line_items`), in the charged currency's smallest unit.
    Part {
        item_id: &'a str,
        amount: u64,
    },
}

fn amount<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Written {
        Text(String),
        Number(u64),
    }

    match Written::deserialize(deserializer)? {
        Written::Text(text) => text.parse().map_err(serde::de::Error::custom),
        Written::Number(number) => Ok(number),
    }
}
