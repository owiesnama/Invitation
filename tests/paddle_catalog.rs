use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use app::config::services::Paddle;
use app::models::{Entitlement, EntitlementEnd, Invitation, Order, Package, PaddlePrice, Snapshot};
use app::support::money::Unit;
use app::support::paddle::{Api, Environment, Sold};
use app::support::paddle_catalog::{self, Report, wanted_for};
use laravel::http::Method;
use laravel::http::client::{self, HttpFake, Request};
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::Value;

fn api() -> Api {
    Api::new(&Paddle {
        environment: Some("sandbox".into()),
        api_key: Some("made-up-api-key".into()),
        client_token: None,
        webhook_secret: None,
    })
    .expect("the made-up settings are complete")
}

fn listed(items: &[Value]) -> Value {
    json!({ "data": items, "meta": { "pagination": { "per_page": 200, "has_more": false } } })
}

fn product(id: &str, name: &str, package: &str) -> Value {
    json!({ "id": id, "name": name, "status": "active", "custom_data": { "package": package } })
}

fn price(id: &str, product_id: &str, package: &str, upgrade_from: Option<&str>, amount: u64) -> Value {
    let mut custom_data = json!({ "package": package });
    if let Some(upgrade_from) = upgrade_from {
        custom_data["upgrade_from"] = json!(upgrade_from);
    }

    json!({
        "id": id,
        "product_id": product_id,
        "unit_price": { "amount": amount.to_string(), "currency_code": "USD" },
        "tax_mode": "internal",
        "status": "active",
        "custom_data": custom_data,
    })
}

/// The catalog as `paddle:catalog --apply` leaves it for the packages the migrations sell.
fn complete() -> (Vec<Value>, Vec<Value>) {
    (
        vec![
            product("pro_basic", "أساسية · Basic", "basic"),
            product("pro_standard", "مميّزة · Standard", "standard"),
            product("pro_premium", "فاخرة · Premium", "premium"),
        ],
        vec![
            price("pri_basic", "pro_basic", "basic", None, 500),
            price("pri_standard", "pro_standard", "standard", None, 1_500),
            price("pri_standard_basic", "pro_standard", "standard", Some("basic"), 1_000),
            price("pri_premium", "pro_premium", "premium", None, 2_500),
            price("pri_premium_basic", "pro_premium", "premium", Some("basic"), 2_000),
            price(
                "pri_premium_standard",
                "pro_premium",
                "premium",
                Some("standard"),
                1_000,
            ),
        ],
    )
}

/// A Paddle sandbox holding `products` and `prices`: it lists them, gives what is created a new id and answers a
/// patch with the entity's id. Anything else fails the test.
fn paddle(products: Vec<Value>, prices: Vec<Value>) -> HttpFake {
    let next = Arc::new(AtomicU64::new(1));
    let made = move |prefix: &str, request: &Request| {
        let mut entity = request.data();
        entity["id"] = json!(format!("{prefix}_new{}", next.fetch_add(1, Ordering::SeqCst)));

        json!({ "data": entity })
    };
    let patched = |request: &Request| {
        let id = request.url().rsplit('/').next().unwrap_or_default().to_owned();

        json!({ "data": {
            "id": id,
            "name": "patched",
            "product_id": "pro_patched",
            "unit_price": { "amount": "0", "currency_code": "USD" },
        } })
    };
    let (new_product, new_price) = (made.clone(), made);

    client::fake()
        .with(
            "sandbox-api.paddle.com/products*",
            move |request: &Request| match *request.method() {
                Method::GET => listed(&products),
                Method::POST => new_product("pro", request),
                _ => patched(request),
            },
        )
        .with(
            "sandbox-api.paddle.com/prices*",
            move |request: &Request| match *request.method() {
                Method::GET => listed(&prices),
                Method::POST => new_price("pri", request),
                _ => patched(request),
            },
        )
        .prevent_stray_requests()
}

async fn sync(apply: bool) -> laravel::Result<Report> {
    Ok(paddle_catalog::sync(&api(), apply)
        .await?
        .expect("the made-up Paddle answers"))
}

fn writes(http: &HttpFake) -> usize {
    http.recorded()
        .iter()
        .filter(|(request, _)| request.method() != Method::GET)
        .count()
}

async fn rows() -> laravel::Result<Vec<PaddlePrice>> {
    PaddlePrice::query().order_by(PaddlePrice::id.asc()).get().await
}

#[laravel::test]
async fn three_packages_want_three_prices_and_three_upgrades(_app: Application) -> laravel::Result<()> {
    let on_sale = Package::sold().await?;

    let wanted: Vec<(String, Option<String>, u64)> = on_sale
        .iter()
        .flat_map(|package| wanted_for(package, &on_sale))
        .map(|wanted| (wanted.package, wanted.upgrade_from, wanted.amount))
        .collect();

    assert_eq!(
        wanted,
        [
            ("basic".to_string(), None, 500),
            ("standard".to_string(), None, 1_500),
            ("standard".to_string(), Some("basic".to_string()), 1_000),
            ("premium".to_string(), None, 2_500),
            ("premium".to_string(), Some("basic".to_string()), 2_000),
            ("premium".to_string(), Some("standard".to_string()), 1_000),
        ]
    );

    Ok(())
}

#[laravel::test]
async fn without_apply_it_says_what_is_missing_and_changes_nothing(_app: Application) -> laravel::Result<()> {
    let http = paddle(Vec::new(), Vec::new());

    let report = sync(false).await?;

    assert_eq!(report.changes, 9, "three products and six prices");
    assert!(
        report
            .lines
            .iter()
            .any(|line| line.contains("create") && line.contains("Premium, upgrade from Basic: 20 USD")),
        "{:?}",
        report.lines
    );
    assert_eq!(writes(&http), 0);
    assert!(rows().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn apply_makes_an_empty_catalog_and_keeps_its_ids(_app: Application) -> laravel::Result<()> {
    let http = paddle(Vec::new(), Vec::new());

    let report = sync(true).await?;

    assert_eq!(report.changes, 9);
    http.assert_sent(|request| {
        request.method() == Method::POST
            && request.url().ends_with("/products")
            && request.data()["name"] == "أساسية · Basic"
            && request.data()["custom_data"] == json!({ "package": "basic" })
    });
    http.assert_sent(|request| {
        let body = request.data();

        request.method() == Method::POST
            && request.url().ends_with("/prices")
            && body["unit_price"] == json!({ "amount": "2000", "currency_code": "USD" })
            && body["custom_data"] == json!({ "package": "premium", "upgrade_from": "basic" })
            && body["product_id"].as_str().is_some_and(|id| id.starts_with("pro_new"))
    });
    assert_eq!(writes(&http), 9);
    let rows = rows().await?;
    assert_eq!(rows.len(), 6);
    assert!(rows.iter().all(|row| row.environment == "sandbox"
        && row.currency == "USD"
        && row.archived_at.is_none()
        && row.paddle_price_id.starts_with("pri_new")));
    let upgrade = rows
        .iter()
        .find(|row| row.package == "standard" && row.upgrade_from.as_deref() == Some("basic"))
        .expect("the upgrade from Basic to Standard is kept");
    assert_eq!(upgrade.amount, 1_000);

    Ok(())
}

#[laravel::test]
async fn a_catalog_already_in_place_is_recognised_and_only_its_ids_are_kept(_app: Application) -> laravel::Result<()> {
    let (products, prices) = complete();
    let http = paddle(products, prices);

    let first = sync(true).await?;
    let again = sync(true).await?;

    assert_eq!((first.changes, again.changes), (0, 0));
    assert_eq!(writes(&http), 0, "nothing is created twice");
    let rows = rows().await?;
    assert_eq!(rows.len(), 6, "and each id is kept once");
    assert!(
        rows.iter()
            .any(|row| row.paddle_price_id == "pri_premium_standard" && row.paddle_product_id == "pro_premium")
    );

    Ok(())
}

#[laravel::test]
async fn a_changed_price_is_a_new_paddle_price_and_the_old_one_is_archived(_app: Application) -> laravel::Result<()> {
    let (products, prices) = complete();
    let http = paddle(products, prices);
    sync(true).await?;
    let mut basic = Package::find_by_slug("basic").await?.expect("Basic is sold");
    update!(basic { price: 700u64 }).await?;

    let report = sync(true).await?;

    // Basic itself, and the two upgrades from it, whose difference changed: three archived, three created.
    assert_eq!(report.changes, 6);
    for id in ["pri_basic", "pri_standard_basic", "pri_premium_basic"] {
        http.assert_sent(|request| {
            request.method() == Method::PATCH
                && request.url().ends_with(&format!("/prices/{id}"))
                && request.data() == json!({ "status": "archived" })
        });
    }
    http.assert_sent(|request| {
        request.method() == Method::POST
            && request.data()["unit_price"]["amount"] == "700"
            && request.data()["product_id"] == "pro_basic"
    });
    http.assert_not_sent(|request| request.method() == Method::POST && request.url().ends_with("/products"));
    let rows = rows().await?;
    let current: Vec<&PaddlePrice> = rows.iter().filter(|row| row.archived_at.is_none()).collect();
    assert_eq!((rows.len(), current.len()), (9, 6));
    assert!(
        rows.iter()
            .any(|row| row.paddle_price_id == "pri_basic" && row.archived_at.is_some())
    );
    assert!(current.iter().any(|row| row.package == "basic" && row.amount == 700));

    Ok(())
}

#[laravel::test]
async fn what_it_didnt_make_is_never_touched(_app: Application) -> laravel::Result<()> {
    let (mut products, mut prices) = complete();
    products.push(json!({ "id": "pro_hand", "name": "Made by hand", "status": "active" }));
    prices.push(json!({
        "id": "pri_hand",
        "product_id": "pro_hand",
        "unit_price": { "amount": "999", "currency_code": "USD" },
        "tax_mode": "external",
        "status": "active",
    }));
    let http = paddle(products, prices);

    let report = sync(true).await?;

    assert_eq!(report.changes, 0);
    assert_eq!(writes(&http), 0);
    assert!(rows().await?.iter().all(|row| row.paddle_price_id != "pri_hand"));

    Ok(())
}

#[laravel::test]
async fn a_package_no_longer_sold_has_its_prices_archived(_app: Application) -> laravel::Result<()> {
    let (products, prices) = complete();
    let http = paddle(products, prices);
    sync(true).await?;
    let mut premium = Package::find_by_slug("premium").await?.expect("Premium is sold");
    update!(premium { available: false }).await?;

    let report = sync(true).await?;

    assert_eq!(report.changes, 3, "{:?}", report.lines);
    assert_eq!(
        http.recorded()
            .iter()
            .filter(|(request, _)| request.method() == Method::PATCH && request.url().contains("/prices/pri_premium"))
            .count(),
        3
    );
    let current = PaddlePrice::current(Environment::Sandbox).await?;
    assert_eq!(current.len(), 3);
    assert!(current.iter().all(|row| row.package != "premium"));

    Ok(())
}

#[laravel::test]
async fn an_order_is_sold_by_its_catalog_price_or_a_one_off_on_the_packages_product(
    app: Application,
) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    assert_eq!(
        PaddlePrice::sold_for(Environment::Sandbox, &order).await?,
        None,
        "no product for Basic until the catalog is made"
    );

    let (products, prices) = complete();
    let _http = paddle(products, prices);
    sync(true).await?;

    assert_eq!(
        PaddlePrice::sold_for(Environment::Sandbox, &order).await?,
        Some(Sold::Catalog {
            price_id: "pri_basic".into()
        })
    );
    assert_eq!(
        PaddlePrice::sold_for(Environment::Live, &order).await?,
        None,
        "the live account's catalog is its own"
    );

    // Ordered before a price change: what it charges is no longer a catalog price.
    let older = Order::factory()
        .state(|order, _| order.due(400u64).charged_amount(400u64))
        .create()
        .await?;
    assert_eq!(
        PaddlePrice::sold_for(Environment::Sandbox, &older).await?,
        Some(Sold::OneOff {
            product_id: "pro_basic".into()
        })
    );

    // An upgrade from Basic to Standard, which shares its 10 dollars with the upgrade from Standard to Premium.
    let invitation = Invitation::factory().create().await?;
    app.command(&format!("package:grant {} basic --paid=5 --note=x", invitation.slug))
        .await
        .assert_successful();
    let replaced = Entitlement::query()
        .filter(Entitlement::invitation_id.eq(invitation.id))
        .first()
        .await?
        .expect("Basic was granted");
    let standard = Package::find_by_slug("standard").await?.expect("Standard is sold");
    let snapshot: Snapshot = standard.snapshot();
    let upgrade = Order::factory()
        .for_invitation(&invitation)
        .state(move |order, _| {
            order
                .package_id(standard.id)
                .snapshot(snapshot.clone())
                .due(1_000u64)
                .charged_amount(1_000u64)
                .charged_currency(Unit::Usd.code())
                .replaces_id(Some(replaced.id))
                .replaces_reason(Some(EntitlementEnd::Upgraded))
        })
        .create()
        .await?;
    assert_eq!(
        PaddlePrice::sold_for(Environment::Sandbox, &upgrade).await?,
        Some(Sold::Catalog {
            price_id: "pri_standard_basic".into()
        })
    );

    Ok(())
}

#[laravel::test]
async fn the_command_needs_paddles_settings(app: Application) -> laravel::Result<()> {
    let http = client::fake().prevent_stray_requests();

    app.command("paddle:catalog --apply")
        .await
        .assert_error_output_contains("PADDLE_ENVIRONMENT, PADDLE_API_KEY");

    http.assert_nothing_sent();
    assert!(rows().await?.is_empty());

    Ok(())
}
