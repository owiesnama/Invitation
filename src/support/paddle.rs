//! Paddle's API, the few calls checkout makes with the framework's HTTP client: creating, reading and cancelling an
//! order's transaction, its invoice, reading and asking for refund adjustments, and the catalog's products and
//! prices, which `paddle:catalog` makes from the packages. Only the fields the platform uses
//! are read. The API key is sent as a bearer token and is never in a log, an error or `Debug`; requests are logged by
//! host only. Fields and behaviour not yet seen in a sandbox run are marked in `docs/phases/phase-6.md` as "to
//! confirm in the sandbox run".

use std::fmt;

use hmac::{Hmac, KeyInit, Mac};

use laravel::http::client::{self, PendingRequest, Response};
use laravel::time::{Timestamp, ToSpan};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer};
use serde_json::{Value, json};
use sha2::Sha256;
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

/// The tax category of every package's product. `standard` needs no approval from Paddle.
const TAX_CATEGORY: &str = "standard";

/// How many products or prices a page of the catalog holds, Paddle's most.
const CATALOG_PAGE: u32 = 200;

/// How many pages of the catalog are read before giving up: far more than three packages fill.
const CATALOG_PAGES: usize = 20;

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

    /// As `PADDLE_ENVIRONMENT` and `paddle_prices.environment` write it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Sandbox => "sandbox",
            Self::Live => "live",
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
}

impl fmt::Debug for Api {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Api")
            .field("environment", &self.environment)
            .field("key", &"[hidden]")
            .finish()
    }
}

impl Api {
    /// With the application's `PADDLE_*` settings.
    pub fn configured() -> Result<Self, Error> {
        Self::new(laravel::config().section::<Paddle>())
    }

    /// Needs the environment and the API key.
    pub fn new(settings: &Paddle) -> Result<Self, Error> {
        let environment = settings.environment.as_deref().and_then(Environment::named);
        let key = settings.api_key.as_deref().map(str::trim).filter(|key| !key.is_empty());

        match (environment, key) {
            (Some(environment), Some(key)) => Ok(Self {
                environment,
                key: key.to_owned(),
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

    /// `POST /transactions` for `order`: one item, quantity 1, and `custom_data` holding the order's id alone. The
    /// item is the catalog price `sold` names, or a price given in the request on the package's catalog product, at
    /// the order's charged amount and currency. The buyer's email isn't sent: Paddle.js fills it in at checkout.
    pub async fn create_transaction(&self, order: &Order, sold: &Sold) -> Result<Transaction, Error> {
        let item = match sold {
            Sold::Catalog { price_id } => json!({ "quantity": 1, "price_id": price_id }),
            Sold::OneOff { product_id } => {
                let name = item_name(order);

                json!({
                    "quantity": 1,
                    "price": {
                        "name": name,
                        "description": name,
                        "product_id": product_id,
                        "unit_price": {
                            "amount": order.charged_amount.to_string(),
                            "currency_code": order.charged_currency,
                        },
                        "tax_mode": TAX_MODE,
                        "quantity": { "minimum": 1, "maximum": 1 },
                    },
                })
            }
        };
        let body = json!({
            "items": [item],
            "currency_code": order.charged_currency,
            "custom_data": { "order_id": order.id.to_string() },
        });

        data(self.request().post("/transactions").json(body)).await
    }

    /// `GET /products`: every active product of the catalog.
    pub async fn products(&self) -> Result<Vec<Product>, Error> {
        self.catalog("/products").await
    }

    /// `GET /prices`: every active price of the catalog.
    pub async fn prices(&self) -> Result<Vec<CatalogPrice>, Error> {
        self.catalog("/prices").await
    }

    /// `POST /products`: a package's product, which carries its slug in `custom_data`.
    pub async fn create_product(&self, name: &str, package: &str) -> Result<Product, Error> {
        let body = json!({
            "name": name,
            "tax_category": TAX_CATEGORY,
            "custom_data": { "package": package },
        });

        data(self.request().post("/products").json(body)).await
    }

    /// `PATCH /products/{id}`: the product's name, after its package was renamed.
    pub async fn rename_product(&self, id: &str, name: &str) -> Result<Product, Error> {
        let request = self.request().patch("/products/{id}").url_parameters([("id", id)]);

        data(request.json(json!({ "name": name }))).await
    }

    /// `POST /prices`: a one-time price for one of a product, tax included, which carries its package's slug and
    /// the one upgraded from in `custom_data`.
    pub async fn create_price(&self, price: &NewPrice<'_>) -> Result<CatalogPrice, Error> {
        let mut custom_data = json!({ "package": price.package });
        if let Some(upgrade_from) = price.upgrade_from {
            custom_data["upgrade_from"] = json!(upgrade_from);
        }
        let body = json!({
            "product_id": price.product_id,
            "name": price.description,
            "description": price.description,
            "unit_price": { "amount": price.amount.to_string(), "currency_code": price.currency },
            "tax_mode": TAX_MODE,
            "quantity": { "minimum": 1, "maximum": 1 },
            "custom_data": custom_data,
        });

        data(self.request().post("/prices").json(body)).await
    }

    /// `PATCH /prices/{id}` to `archived`: it can't be sold again, and stays on the transactions it was sold on.
    pub async fn archive_price(&self, id: &str) -> Result<CatalogPrice, Error> {
        let request = self.request().patch("/prices/{id}").url_parameters([("id", id)]);

        data(request.json(json!({ "status": "archived" }))).await
    }

    /// Every active entity of one of the catalog's lists, page after page in the order of their ids.
    async fn catalog<T: DeserializeOwned + Identified>(&self, path: &str) -> Result<Vec<T>, Error> {
        let mut all: Vec<T> = Vec::new();

        for _ in 0..CATALOG_PAGES {
            let mut query = vec![
                ("status", "active".to_owned()),
                ("per_page", CATALOG_PAGE.to_string()),
                ("order_by", "id[ASC]".to_owned()),
            ];
            if let Some(last) = all.last() {
                query.push(("after", last.id().to_owned()));
            }
            let list: List<T> = answer(self.request().get(path).query(query)).await?;
            let (read, more) = (list.data.len(), list.meta.pagination.has_more);
            all.extend(list.data);
            if !more || read == 0 {
                return Ok(all);
            }
        }

        Err(Error::Unreadable(format!(
            "the catalog has more than {CATALOG_PAGES} pages of {path}"
        )))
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

/// Whether `body` was signed with `secret`, as its `Paddle-Signature` header (`ts=…;h1=…`) says: some `h1` is the
/// HMAC-SHA256 of `ts:body`, compared in constant time.
pub fn signed(secret: &str, header: &str, body: &[u8]) -> bool {
    let parts = || header.split(';').filter_map(|part| part.trim().split_once('='));
    let Some((_, timestamp)) = parts().find(|(name, _)| *name == "ts") else {
        return false;
    };

    parts()
        .filter(|(name, _)| *name == "h1")
        .filter_map(|(_, signature)| hex::decode(signature).ok())
        .any(|signature| {
            let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC takes a key of any length");
            mac.update(timestamp.as_bytes());
            mac.update(b":");
            mac.update(body);

            mac.verify_slice(&signature).is_ok()
        })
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

/// What an order's transaction is created with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sold {
    /// A price of the catalog, at exactly what the order charges.
    Catalog { price_id: String },
    /// A price given with the transaction, on the package's catalog product.
    OneOff { product_id: String },
}

/// An entity of the catalog, which a list pages through by id.
trait Identified {
    fn id(&self) -> &str;
}

/// A package's product in the catalog.
#[derive(Clone, Debug, Deserialize)]
pub struct Product {
    pub id: String,
    pub name: String,
    #[serde(default)]
    custom_data: Option<Value>,
}

impl Product {
    /// The slug of the package it was made for, or none for a product `paddle:catalog` didn't make.
    pub fn package(&self) -> Option<&str> {
        tagged(&self.custom_data, "package")
    }
}

impl Identified for Product {
    fn id(&self) -> &str {
        &self.id
    }
}

/// A price of the catalog.
#[derive(Clone, Debug, Deserialize)]
pub struct CatalogPrice {
    pub id: String,
    pub product_id: String,
    pub unit_price: Money,
    #[serde(default)]
    pub tax_mode: String,
    #[serde(default)]
    custom_data: Option<Value>,
}

impl CatalogPrice {
    /// The slug of the package it sells, or none for a price `paddle:catalog` didn't make.
    pub fn package(&self) -> Option<&str> {
        tagged(&self.custom_data, "package")
    }

    /// The slug of the package it upgrades from, or none for a full price.
    pub fn upgrade_from(&self) -> Option<&str> {
        tagged(&self.custom_data, "upgrade_from")
    }
}

impl Identified for CatalogPrice {
    fn id(&self) -> &str {
        &self.id
    }
}

fn tagged<'a>(custom_data: &'a Option<Value>, key: &str) -> Option<&'a str> {
    custom_data
        .as_ref()?
        .get(key)?
        .as_str()
        .filter(|value| !value.is_empty())
}

/// A price to add to the catalog.
#[derive(Clone, Copy, Debug)]
pub struct NewPrice<'a> {
    pub product_id: &'a str,
    /// What Paddle shows for it, such as "Premium, upgrade from Basic".
    pub description: &'a str,
    /// In the smallest unit of `currency`.
    pub amount: u64,
    pub currency: &'a str,
    pub package: &'a str,
    pub upgrade_from: Option<&'a str>,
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
