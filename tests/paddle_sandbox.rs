//! The Phase 6 gate's sandbox run: the client against a real Paddle sandbox account, never a live one. Ignored, so
//! `cargo test` never reaches the network. Run by the developer as `docs/phases/phase-6.md` ("Sandbox run") says,
//! with the sandbox key in `PADDLE_SANDBOX_API_KEY`. Prints ids, statuses and amounts, never the key.

use app::config::services::Paddle;
use app::models::Order;
use app::support::money::{self, Charge};
use app::support::paddle::{Adjustments, Api, Environment, Refund, RefundOf, Transaction};
use laravel::testing::prelude::*;

fn sandbox() -> Api {
    let key = std::env::var("PADDLE_SANDBOX_API_KEY").expect("set PADDLE_SANDBOX_API_KEY to a sandbox API key");
    let api = Api::new(&Paddle {
        environment: Some("sandbox".into()),
        api_key: Some(key),
        client_token: None,
        webhook_secret: None,
        product_id: std::env::var("PADDLE_SANDBOX_PRODUCT_ID").ok(),
    })
    .expect("the sandbox settings are complete");
    assert_eq!(api.environment(), Environment::Sandbox);

    api
}

fn describe(label: &str, transaction: &Transaction) {
    println!(
        "{label}: {} {:?}, currency {}, order {:?}, items {:?}, totals {:?}, line items {:?}, checkout {:?}",
        transaction.id,
        transaction.status,
        transaction.currency_code,
        transaction.order_id(),
        transaction
            .items
            .iter()
            .map(|item| (item.quantity, &item.price.unit_price))
            .collect::<Vec<_>>(),
        transaction.details.as_ref().map(|details| &details.totals),
        transaction
            .details
            .as_ref()
            .map(|details| details.line_items.iter().map(|item| &item.id).collect::<Vec<_>>()),
        transaction
            .checkout
            .as_ref()
            .and_then(|checkout| checkout.url.as_deref()),
    );
}

async fn order_in(currency: Charge) -> laravel::Result<Order> {
    let charged = money::charged_in(9_900, currency);

    Order::factory()
        .state(move |order, _| {
            order
                .charged_amount(charged.amount)
                .charged_currency(charged.currency.code())
        })
        .create()
        .await
}

/// Gate items 2, 3, 4, 6 and 8: a transaction in USD and one in SAR, read back, their adjustments listed, cancelled,
/// except the USD one while `PADDLE_SANDBOX_KEEP` is set, to pay it.
#[laravel::test]
#[ignore = "reaches Paddle's sandbox; run by hand for the Phase 6 gate"]
async fn sandbox_transactions(_app: Application) -> laravel::Result<()> {
    let api = sandbox();

    for currency in [Charge::Usd, Charge::Sar] {
        let order = order_in(currency).await?;
        let created = match api.create_transaction(&order).await {
            Ok(created) => created,
            Err(error) => {
                println!("{} refused: {error}", currency.code());
                continue;
            }
        };
        describe(&format!("{} created", currency.code()), &created);

        describe(
            "read back",
            &api.transaction(&created.id).await.expect("read the transaction"),
        );
        let filter = Adjustments {
            transaction_ids: vec![&created.id],
            ..Adjustments::default()
        };
        match api.adjustments(&filter).await {
            Ok(page) => println!("adjustments: {} (more: {})", page.items.len(), page.has_more),
            Err(error) => println!("adjustments refused: {error}"),
        }
        if currency == Charge::Usd && std::env::var("PADDLE_SANDBOX_KEEP").is_ok() {
            println!("kept open, to pay with a test card");
            continue;
        }
        match api.cancel_transaction(&created.id).await {
            Ok(cancelled) => describe("cancelled", &cancelled),
            Err(error) => println!("cancel refused: {error}"),
        }
    }

    Ok(())
}

/// Gate item 8 and the refund: a transaction paid with a test card (`PADDLE_SANDBOX_TRANSACTION`) read, its invoice
/// and adjustments, and with `PADDLE_SANDBOX_REFUND=full` or `=partial` (100 cents) a refund asked for.
#[laravel::test]
#[ignore = "reaches Paddle's sandbox; run by hand for the Phase 6 gate"]
async fn sandbox_paid_transaction(_app: Application) -> laravel::Result<()> {
    let api = sandbox();
    let id = std::env::var("PADDLE_SANDBOX_TRANSACTION").expect("set PADDLE_SANDBOX_TRANSACTION to a paid txn_ id");

    let paid = api.transaction(&id).await.expect("read the transaction");
    describe("paid", &paid);
    match api.invoice_url(&id).await {
        Ok(_) => println!("invoice: a link was given"),
        Err(error) => println!("invoice refused: {error}"),
    }

    let refund = std::env::var("PADDLE_SANDBOX_REFUND").unwrap_or_default();
    let item_id = paid
        .details
        .as_ref()
        .and_then(|details| details.line_items.first())
        .map(|item| item.id.clone());
    let of = match (refund.as_str(), &item_id) {
        ("full", _) => Some(RefundOf::Whole),
        ("partial", Some(item_id)) => Some(RefundOf::Part { item_id, amount: 100 }),
        _ => None,
    };
    if let Some(of) = of {
        let asked = Refund {
            transaction_id: &id,
            reason: "Sandbox run for the Phase 6 gate",
            of,
        };
        match api.refund(&asked).await {
            Ok(adjustment) => println!("refund: {adjustment:?}"),
            Err(error) => println!("refund refused: {error}"),
        }
    }

    let filter = Adjustments {
        transaction_ids: vec![&id],
        ..Adjustments::default()
    };
    for adjustment in api.adjustments(&filter).await.expect("list the adjustments").items {
        println!("adjustment: {adjustment:?}");
        let read = api.adjustment(&adjustment.id).await.expect("read the adjustment by id");
        println!("by id: {}", if read.is_some() { "found" } else { "not found" });
    }

    Ok(())
}
