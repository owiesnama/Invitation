//! The Phase 6 gate's sandbox run: the client against a real Paddle sandbox account, never a live one. Ignored, so
//! `cargo test` never reaches the network. Run by the developer as `docs/phases/phase-6.md` ("Sandbox run") says,
//! with the sandbox key in `PADDLE_SANDBOX_API_KEY`. Prints ids, statuses and amounts, never the key, and a
//! `CHECK:` line for every field that came back missing, empty or unknown, since the client reads those without
//! failing.

use app::config::services::Paddle;
use app::models::{Order, PaddlePrice};
use app::support::money::Unit;
use app::support::paddle::{
    Adjustment, AdjustmentAction, AdjustmentStatus, Adjustments, Api, Environment, Refund, RefundOf, Sold, Transaction,
    TransactionStatus,
};
use app::support::paddle_catalog;
use laravel::testing::prelude::*;

fn sandbox() -> Api {
    let key = std::env::var("PADDLE_SANDBOX_API_KEY").expect("set PADDLE_SANDBOX_API_KEY to a sandbox API key");
    assert!(
        !key.trim().starts_with("pdl_live"),
        "PADDLE_SANDBOX_API_KEY is a live key: use a sandbox one"
    );
    let api = Api::new(&Paddle {
        environment: Some("sandbox".into()),
        api_key: Some(key),
        client_token: None,
        webhook_secret: None,
    })
    .expect("the sandbox settings are complete");
    assert_eq!(api.environment(), Environment::Sandbox);

    api
}

fn check(missing: bool, what: &str) {
    if missing {
        println!("CHECK: {what}");
    }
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
            .map(|item| (item.quantity, &item.price.id, &item.price.unit_price))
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
    check(
        transaction.status == TransactionStatus::Other,
        "the status is one the client doesn't know",
    );
    check(transaction.order_id().is_none(), "no custom_data.order_id");
    check(transaction.items.is_empty(), "no items");
    check(transaction.details.is_none(), "no details");
    check(
        transaction
            .details
            .as_ref()
            .is_some_and(|details| details.line_items.is_empty()),
        "no details.line_items",
    );
    check(
        transaction
            .checkout
            .as_ref()
            .and_then(|checkout| checkout.url.as_ref())
            .is_none(),
        "no checkout.url",
    );
}

fn describe_adjustment(adjustment: &Adjustment) {
    println!("adjustment: {adjustment:?}");
    check(
        adjustment.action == AdjustmentAction::Other,
        "the action is one the client doesn't know",
    );
    check(
        adjustment.status == AdjustmentStatus::Other,
        "the status is one the client doesn't know",
    );
}

async fn order_in(currency: Unit) -> laravel::Result<Order> {
    // Basic: 5 USD, or the same at the riyal's peg.
    let amount: u64 = match currency {
        Unit::Usd => 500,
        Unit::Sar => 1_875,
    };

    Order::factory()
        .state(move |order, _| order.charged_amount(amount).charged_currency(currency.code()))
        .create()
        .await
}

/// The catalog made from the packages on sale, or recognised if it is already there, with its price ids kept in the
/// test's own database, and what each order would be sold by.
async fn catalog(api: &Api) -> laravel::Result<()> {
    match paddle_catalog::sync(api, true).await? {
        Ok(report) => {
            println!("catalog: {} changes", report.changes);
            for line in &report.lines {
                println!("{line}");
            }
        }
        Err(error) => println!("CHECK: the catalog refused: {error}"),
    }
    for price in PaddlePrice::current(Environment::Sandbox).await? {
        println!(
            "kept: {} {:?} {} {} as {} on {}",
            price.package,
            price.upgrade_from,
            price.amount,
            price.currency,
            price.paddle_price_id,
            price.paddle_product_id
        );
    }

    Ok(())
}

/// Gate items 2, 3, 4, 6 and 8: the catalog, then a transaction in USD by its catalog price and one in SAR by a
/// one-off price on the package's product, read back, their adjustments listed, cancelled, except the USD one while
/// `PADDLE_SANDBOX_KEEP` is set, to pay it or to open and close its checkout.
#[laravel::test]
#[ignore = "reaches Paddle's sandbox; run by hand for the Phase 6 gate"]
async fn sandbox_transactions(_app: Application) -> laravel::Result<()> {
    let api = sandbox();
    catalog(&api).await?;

    for currency in [Unit::Usd, Unit::Sar] {
        let order = order_in(currency).await?;
        let Some(sold) = PaddlePrice::sold_for(Environment::Sandbox, &order).await? else {
            println!("CHECK: {} has no product in the catalog", currency.code());
            continue;
        };
        println!("{} sold by {sold:?}", currency.code());
        check(
            currency == Unit::Usd && !matches!(sold, Sold::Catalog { .. }),
            "the USD order isn't sold by a catalog price",
        );
        let created = match api.create_transaction(&order, &sold).await {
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
        if currency == Unit::Usd && std::env::var("PADDLE_SANDBOX_KEEP").is_ok() {
            println!("kept open: pay it, or open its checkout and close it");
            continue;
        }
        match api.cancel_transaction(&created.id).await {
            Ok(cancelled) => describe("cancelled", &cancelled),
            Err(error) => println!("cancel refused: {error}"),
        }
    }

    Ok(())
}

/// Gate item 4 on a transaction whose checkout was opened (`PADDLE_SANDBOX_CANCEL`): its status before, the cancel,
/// and its status after. Then open its checkout link again to see whether it can still be paid.
#[laravel::test]
#[ignore = "reaches Paddle's sandbox; run by hand for the Phase 6 gate"]
async fn sandbox_cancel_opened_transaction(_app: Application) -> laravel::Result<()> {
    let api = sandbox();
    let id = std::env::var("PADDLE_SANDBOX_CANCEL").expect("set PADDLE_SANDBOX_CANCEL to a kept txn_ id");

    describe("before", &api.transaction(&id).await.expect("read the transaction"));
    match api.cancel_transaction(&id).await {
        Ok(cancelled) => describe("cancelled", &cancelled),
        Err(error) => println!("cancel refused: {error}"),
    }
    describe("after", &api.transaction(&id).await.expect("read the transaction"));

    Ok(())
}

/// Gate item 8 and refunds, on a transaction paid with a test card (`PADDLE_SANDBOX_TRANSACTION`): it is read with
/// its invoice link, `PADDLE_SANDBOX_REFUND=full` or `=partial` (100 cents) asks for a refund, and its adjustments
/// are paged through one at a time and each read by its id.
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
            Ok(adjustment) => describe_adjustment(&adjustment),
            Err(error) => println!("refund refused: {error}"),
        }
    }

    let mut after: Option<String> = None;
    let mut pages = 0;
    loop {
        let filter = Adjustments {
            transaction_ids: vec![&id],
            after: after.as_deref(),
            per_page: Some(1),
            ..Adjustments::default()
        };
        let page = api.adjustments(&filter).await.expect("list the adjustments");
        pages += 1;
        assert!(
            page.items.len() <= 1,
            "per_page=1 gave {} adjustments",
            page.items.len()
        );
        for adjustment in &page.items {
            describe_adjustment(adjustment);
            let read = api.adjustment(&adjustment.id).await.expect("read the adjustment by id");
            println!("by id: {}", if read.is_some() { "found" } else { "not found" });
        }
        match page.items.last() {
            Some(last) if page.has_more => after = Some(last.id.clone()),
            _ => break,
        }
    }
    println!("adjustments paged through in {pages} page(s) of one");

    Ok(())
}
