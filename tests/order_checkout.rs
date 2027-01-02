use app::models::{Entitlement, Invitation, InvitationStatus, Order, OrderStatus, PaddlePrice, User};
use app::support::paddle::{CatalogPrice, Environment};
use app::testing::dashboard;
use laravel::http::Method;
use laravel::http::client::{self, HttpFake, Request};
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::Value;

fn with(checkout: &'static str) -> Application {
    app::testing::configure()
        .with_envs([
            ("CHECKOUT", checkout),
            ("PADDLE_ENVIRONMENT", "sandbox"),
            ("PADDLE_API_KEY", "made-up-api-key"),
            ("PADDLE_CLIENT_TOKEN", "made-up-client-token"),
            ("PADDLE_WEBHOOK_SECRET", "made-up-webhook-secret"),
        ])
        .create()
}

fn open() -> Application {
    with("open")
}

fn admins() -> Application {
    with("admins")
}

/// The sandbox's catalog as `paddle:catalog --apply` keeps it: Basic, and Standard with its upgrade from Basic.
async fn catalog() -> laravel::Result<()> {
    for (id, product, package, upgrade_from, amount) in [
        ("pri_basic", "pro_basic", "basic", None, 500),
        ("pri_standard", "pro_standard", "standard", None, 1_500),
        ("pri_standard_basic", "pro_standard", "standard", Some("basic"), 1_000),
    ] {
        let price: CatalogPrice = serde_json::from_value(json!({
            "id": id,
            "product_id": product,
            "unit_price": { "amount": amount.to_string(), "currency_code": "USD" },
            "tax_mode": "internal",
            "custom_data": { "package": package, "upgrade_from": upgrade_from },
        }))
        .expect("a catalog price");
        PaddlePrice::record(Environment::Sandbox, &price).await?;
    }

    Ok(())
}

/// Paddle's answer for a transaction: what was asked, as a draft, or as `status` says once it exists.
fn answered(id: &str, status: &str, order: u64, price: &str, amount: u64) -> Value {
    json!({ "data": {
        "id": id,
        "status": status,
        "currency_code": "USD",
        "custom_data": { "order_id": order.to_string() },
        "items": [{ "quantity": 1, "price": {
            "id": price,
            "unit_price": { "amount": amount.to_string(), "currency_code": "USD" },
        } }],
        "details": { "totals": { "subtotal": amount.to_string(), "tax": "0", "total": amount.to_string(), "currency_code": "USD" } },
        "updated_at": "2027-01-03T10:00:00Z",
    } })
}

/// A Paddle that creates a transaction for whatever is asked, reads it back as `status`, and cancels on request.
fn paddle(status: &'static str) -> HttpFake {
    client::fake()
        .with(
            "sandbox-api.paddle.com/transactions*",
            move |request: &Request| match *request.method() {
                Method::POST => {
                    let asked = request.data();
                    let id = asked["custom_data"]["order_id"]
                        .as_str()
                        .and_then(|id| id.parse().ok())
                        .unwrap_or(0);
                    let price = asked["items"][0]["price_id"].as_str().unwrap_or("pri_one_off");

                    answered(&format!("txn_made{id}"), "draft", id, price, 0)
                }
                Method::PATCH => answered("txn_made", "canceled", 0, "pri_basic", 500),
                _ => answered("txn_made", status, 1, "pri_basic", 500),
            },
        )
        .prevent_stray_requests()
}

async fn owned() -> laravel::Result<(User, Invitation)> {
    let owner = User::factory().create().await?;
    let invitation = Invitation::factory()
        .for_(Invitation::user, &owner)
        .state(|invitation, _| invitation.status(InvitationStatus::Draft))
        .create()
        .await?;

    Ok((owner, invitation))
}

async fn orders_of(invitation: &Invitation) -> laravel::Result<Vec<Order>> {
    Order::query()
        .filter(Order::invitation_id.eq(invitation.id))
        .order_by(Order::id.asc())
        .get()
        .await
}

async fn start(
    app: &Application,
    owner: &User,
    invitation: &Invitation,
    package: &str,
) -> laravel::testing::TestResponse {
    app.post(dashboard(invitation, "/orders"))
        .acting_as(owner)
        .from(&dashboard(invitation, "/package"))
        .form([("package", package)])
        .await
}

#[laravel::test]
async fn while_checkout_is_closed_nobody_starts_an_order(app: Application) -> laravel::Result<()> {
    let http = client::fake().prevent_stray_requests();
    let (owner, invitation) = owned().await?;

    start(&app, &owner, &invitation, "basic").await.assert_forbidden();
    app.get(dashboard(&invitation, "/package"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("checkout", false)
        .equals("open_order", json!(null));

    http.assert_nothing_sent();
    assert!(orders_of(&invitation).await?.is_empty());

    Ok(())
}

#[laravel::test(app = admins)]
async fn under_admins_only_an_administrator_pays_online(app: Application) -> laravel::Result<()> {
    let _http = paddle("draft");
    catalog().await?;
    let (owner, invitation) = owned().await?;
    let admin = User::factory().admin().create().await?;
    let theirs = Invitation::factory().for_(Invitation::user, &admin).create().await?;

    start(&app, &owner, &invitation, "basic").await.assert_forbidden();
    start(&app, &admin, &theirs, "basic").await.assert_redirect();

    assert_eq!(orders_of(&theirs).await?.len(), 1);

    Ok(())
}

#[laravel::test(app = open)]
async fn an_order_is_made_at_the_quote_and_its_transaction_by_the_catalog_price(
    app: Application,
) -> laravel::Result<()> {
    let http = paddle("draft");
    catalog().await?;
    let (owner, invitation) = owned().await?;

    let response = start(&app, &owner, &invitation, "basic").await;

    let orders = orders_of(&invitation).await?;
    let [order] = orders.as_slice() else {
        panic!("one order is made");
    };
    response.assert_redirect_to(dashboard(&invitation, &format!("/orders/{}", order.id)));
    assert_eq!(
        (
            order.status,
            order.due,
            order.charged_amount,
            order.charged_currency.as_str()
        ),
        (OrderStatus::Pending, 500, 500, "USD")
    );
    assert_eq!(order.user_id, Some(owner.id));
    assert_eq!(order.snapshot.slug, "basic");
    assert_eq!(order.paddle_transaction_id.as_deref(), Some("txn_made1"));
    assert_eq!(order.paddle_price_id.as_deref(), Some("pri_basic"));
    http.assert_sent(|request| {
        let asked = request.data();

        request.method() == Method::POST
            && asked["items"] == json!([{ "quantity": 1, "price_id": "pri_basic" }])
            && asked["custom_data"] == json!({ "order_id": order.id.to_string() })
    });
    assert!(
        Entitlement::active_for(&invitation).await?.is_none(),
        "nothing is active until it is paid"
    );

    app.get(dashboard(&invitation, &format!("/orders/{}", order.id)))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Dashboard/Order")
        .equals("order.status", "pending")
        .equals("order.transaction", "txn_made1")
        .equals("order.package.slug", "basic")
        .equals("order.upgrade", false)
        .equals("order.activated", false)
        .equals("checkout.environment", "sandbox")
        .equals("checkout.client_token", "made-up-client-token");
    app.get(dashboard(&invitation, "/package"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("checkout", true)
        .equals("open_order.id", order.id)
        .equals("open_order.failed", false);

    Ok(())
}

#[laravel::test(app = open)]
async fn the_page_never_holds_the_api_key_or_the_webhook_secret(app: Application) -> laravel::Result<()> {
    let _http = paddle("draft");
    catalog().await?;
    let (owner, invitation) = owned().await?;
    start(&app, &owner, &invitation, "basic").await.assert_redirect();
    let order = &orders_of(&invitation).await?[0];

    let page = app
        .get(dashboard(&invitation, &format!("/orders/{}", order.id)))
        .acting_as(&owner)
        .await
        .assert_ok()
        .text();

    assert!(page.contains("made-up-client-token"));
    assert!(!page.contains("made-up-api-key") && !page.contains("made-up-webhook-secret"));

    Ok(())
}

#[laravel::test(app = open)]
async fn an_upgrade_is_ordered_for_the_difference_by_its_own_price(app: Application) -> laravel::Result<()> {
    let http = paddle("draft");
    catalog().await?;
    let owner = User::factory().create().await?;
    let invitation = Invitation::factory()
        .for_(Invitation::user, &owner)
        .with_package("basic")
        .create()
        .await?;
    let basic = Entitlement::active_for(&invitation).await?.expect("Basic is active");

    start(&app, &owner, &invitation, "standard").await.assert_redirect();

    let order = &orders_of(&invitation).await?[0];
    assert_eq!((order.due, order.replaces_id), (1_000, Some(basic.id)));
    assert_eq!(order.starts_at, Some(basic.started_at));
    assert_eq!(order.paddle_price_id.as_deref(), Some("pri_standard_basic"));
    http.assert_sent(|request| request.data()["items"][0]["price_id"] == "pri_standard_basic");

    // Basic again is no upgrade.
    start(&app, &owner, &invitation, "basic")
        .await
        .assert_redirect_to(dashboard(&invitation, "/package"));
    assert_eq!(orders_of(&invitation).await?.len(), 1);

    Ok(())
}

#[laravel::test(app = open)]
async fn a_new_order_cancels_the_one_still_open(app: Application) -> laravel::Result<()> {
    let http = paddle("draft");
    catalog().await?;
    let (owner, invitation) = owned().await?;

    start(&app, &owner, &invitation, "basic").await.assert_redirect();
    start(&app, &owner, &invitation, "standard").await.assert_redirect();

    let orders = orders_of(&invitation).await?;
    assert_eq!(
        orders.iter().map(|order| order.status).collect::<Vec<_>>(),
        [OrderStatus::Cancelled, OrderStatus::Pending]
    );
    http.assert_sent(|request| {
        request.method() == Method::PATCH
            && request.url().ends_with("/transactions/txn_made1")
            && request.data() == json!({ "status": "canceled" })
    });

    Ok(())
}

#[laravel::test(app = open)]
async fn while_paddle_refuses_no_order_stays_open(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("sandbox-api.paddle.com/*", client::response().status(500))
        .prevent_stray_requests();
    catalog().await?;
    let (owner, invitation) = owned().await?;

    app.post(dashboard(&invitation, "/orders"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/package"))
        .form([("package", "basic")])
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Dashboard/Package")
        .equals("errors.package", "unavailable")
        .equals("open_order", json!(null));

    let orders = orders_of(&invitation).await?;
    assert_eq!(orders[0].status, OrderStatus::Cancelled);

    Ok(())
}

#[laravel::test(app = open)]
async fn without_the_catalog_nothing_is_asked_of_paddle(app: Application) -> laravel::Result<()> {
    let http = client::fake().prevent_stray_requests();
    let (owner, invitation) = owned().await?;

    start(&app, &owner, &invitation, "basic")
        .await
        .assert_redirect_to(dashboard(&invitation, "/package"));

    http.assert_nothing_sent();
    assert_eq!(orders_of(&invitation).await?[0].status, OrderStatus::Cancelled);

    Ok(())
}

#[laravel::test(app = open)]
async fn a_package_without_the_invitations_design_needs_the_acknowledgement(app: Application) -> laravel::Result<()> {
    let _http = paddle("draft");
    catalog().await?;
    let (owner, mut invitation) = owned().await?;
    // A design Basic doesn't include.
    let basic = app::models::Package::find_by_slug("basic")
        .await?
        .expect("Basic is sold");
    let excluded = app::support::themes::library()
        .iter()
        .find(|theme| !basic.limits.allows_theme(&theme.slug))
        .expect("Basic doesn't include every design");
    update!(invitation {
        theme: excluded.slug.clone()
    })
    .await?;

    let packages = app
        .get(dashboard(&invitation, "/package"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .prop("packages")
        .cloned()
        .expect("the packages are listed");
    assert_eq!(packages[0]["excludes_design"], json!(true));

    app.post(dashboard(&invitation, "/orders"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/package"))
        .form([("package", "basic")])
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.package", "design");
    assert!(orders_of(&invitation).await?.is_empty());

    app.post(dashboard(&invitation, "/orders"))
        .acting_as(&owner)
        .form([("package", "basic"), ("acknowledged", "true")])
        .await
        .assert_redirect();
    let order = &orders_of(&invitation).await?[0];
    app.get(dashboard(&invitation, &format!("/orders/{}", order.id)))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("order.excludes_design", excluded.name.ar.as_str());

    Ok(())
}

#[laravel::test(app = open)]
async fn an_order_is_its_invitations_and_its_owners_alone(app: Application) -> laravel::Result<()> {
    let _http = paddle("draft");
    catalog().await?;
    let (owner, invitation) = owned().await?;
    let (someone, theirs) = owned().await?;
    start(&app, &owner, &invitation, "basic").await.assert_redirect();
    let order = &orders_of(&invitation).await?[0];
    let path = format!("/orders/{}", order.id);

    app.get(dashboard(&invitation, &path))
        .acting_as(&someone)
        .await
        .assert_forbidden();
    app.get(dashboard(&theirs, &path))
        .acting_as(&someone)
        .await
        .assert_not_found();
    app.delete(dashboard(&theirs, &path))
        .acting_as(&someone)
        .await
        .assert_not_found();
    app.post(dashboard(&theirs, &format!("{path}/confirmation")))
        .acting_as(&someone)
        .await
        .assert_not_found();
    start(&app, &someone, &invitation, "basic").await.assert_forbidden();

    assert_eq!(orders_of(&invitation).await?[0].status, OrderStatus::Pending);

    Ok(())
}

#[laravel::test(app = open)]
async fn its_owner_cancels_an_order_not_yet_paid(app: Application) -> laravel::Result<()> {
    let http = paddle("draft");
    catalog().await?;
    let (owner, invitation) = owned().await?;
    start(&app, &owner, &invitation, "basic").await.assert_redirect();
    let order = &orders_of(&invitation).await?[0];

    app.delete(dashboard(&invitation, &format!("/orders/{}", order.id)))
        .acting_as(&owner)
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Dashboard/Package")
        .flash("order", "cancelled")
        .equals("open_order", json!(null));

    assert_eq!(orders_of(&invitation).await?[0].status, OrderStatus::Cancelled);
    http.assert_sent(|request| request.method() == Method::PATCH);

    Ok(())
}

#[laravel::test(app = open)]
async fn the_browsers_word_is_checked_with_paddle_before_anything_is_activated(
    app: Application,
) -> laravel::Result<()> {
    catalog().await?;
    let (owner, invitation) = owned().await?;
    {
        let _http = paddle("draft");
        start(&app, &owner, &invitation, "basic").await.assert_redirect();
    }
    let order = &orders_of(&invitation).await?[0];
    assert_eq!(order.id, 1, "the fake reads back order 1's transaction");
    let confirmation = dashboard(&invitation, &format!("/orders/{}/confirmation", order.id));

    // The browser says completed while Paddle's API says the transaction is still waiting.
    {
        let _http = paddle("ready");
        app.post(&confirmation).acting_as(&owner).await.assert_redirect();
    }
    assert_eq!(orders_of(&invitation).await?[0].status, OrderStatus::Pending);
    assert!(Entitlement::active_for(&invitation).await?.is_none());

    let _http = paddle("completed");
    app.post(&confirmation)
        .acting_as(&owner)
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Dashboard/Order")
        .equals("order.status", "paid")
        .equals("order.activated", true);
    // Asked again, as the page does while it waits.
    app.post(&confirmation).acting_as(&owner).await.assert_redirect();

    let active = Entitlement::active_for(&invitation).await?.expect("Basic is active");
    assert_eq!(active.package().slug, "basic");
    let entitlements = Entitlement::query()
        .filter(Entitlement::invitation_id.eq(invitation.id))
        .count()
        .await?;
    assert_eq!(entitlements, 1);

    Ok(())
}

#[laravel::test]
async fn the_payment_link_answers_only_where_paddle_is_configured(app: Application) -> laravel::Result<()> {
    app.get("/pay?_ptxn=txn_made1").await.assert_not_found();

    Ok(())
}

#[laravel::test(app = open)]
async fn the_payment_link_opens_the_checkout_or_leads_the_owner_to_their_order(
    app: Application,
) -> laravel::Result<()> {
    let _http = paddle("draft");
    catalog().await?;
    let (owner, invitation) = owned().await?;
    let someone = User::factory().create().await?;
    start(&app, &owner, &invitation, "basic").await.assert_redirect();
    let order = &orders_of(&invitation).await?[0];

    app.get("/pay?_ptxn=txn_made1")
        .await
        .assert_inertia()
        .component("Pay")
        .equals("checkout.environment", "sandbox");
    app.get("/pay?_ptxn=txn_made1")
        .acting_as(&someone)
        .await
        .assert_inertia()
        .component("Pay");
    app.get("/pay?_ptxn=txn_made1")
        .acting_as(&owner)
        .await
        .assert_redirect_to(dashboard(&invitation, &format!("/orders/{}", order.id)));
    app.get(app::testing::at(&invitation, "/pay")).await.assert_not_found();

    Ok(())
}
