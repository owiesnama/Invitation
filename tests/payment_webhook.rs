use app::models::{
    Entitlement, EntitlementEnd, EntitlementSource, Invitation, InvitationStatus, Order, OrderProblem, OrderStatus,
    Package, PaymentEvent, PaymentEventOutcome,
};
use app::support::paddle;
use hmac::{Hmac, KeyInit, Mac};
use laravel::http::client::{self, HttpFake};
use laravel::model::update;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;
use sha2::Sha256;

const SECRET: &str = "made-up-webhook-secret";
const WEBHOOK: &str = "/api/webhooks/payment";
const TRANSACTION: &str = "txn_01made";

fn with_paddle() -> Application {
    app::testing::configure()
        .with_envs([
            ("PADDLE_ENVIRONMENT", "sandbox"),
            ("PADDLE_API_KEY", "made-up-api-key"),
            ("PADDLE_CLIENT_TOKEN", "made-up-client-token"),
            ("PADDLE_WEBHOOK_SECRET", SECRET),
        ])
        .create()
}

fn signature(secret: &str, timestamp: &str, body: &str) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(format!("{timestamp}:{body}").as_bytes());

    format!("ts={timestamp};h1={}", hex::encode(mac.finalize().into_bytes()))
}

/// An event as Paddle sends it, with a buyer's details the server must never keep.
fn event(id: &str, event_type: &str, subject: &str, occurred_at: &str) -> String {
    json!({
        "event_id": id,
        "event_type": event_type,
        "occurred_at": occurred_at,
        "notification_id": "ntf_01made",
        "data": { "id": subject, "status": "completed", "customer": { "email": "buyer@example.test" } },
    })
    .to_string()
}

async fn deliver(app: &Application, body: &str) -> TestResponse {
    app.post(WEBHOOK)
        .header("content-type", "application/json")
        .header("paddle-signature", signature(SECRET, "1798800000", body))
        .body(body.to_owned())
        .await
}

/// Paddle's transaction for `order`, as its API answers.
fn transaction(order: &Order, status: &str, amount: u64) -> Value {
    json!({ "data": {
        "id": TRANSACTION,
        "status": status,
        "currency_code": "USD",
        "custom_data": { "order_id": order.id.to_string() },
        "items": [{ "quantity": 1, "price": {
            "id": "pri_01made",
            "unit_price": { "amount": amount.to_string(), "currency_code": "USD" },
        } }],
        "details": { "totals": { "subtotal": "500", "tax": "75", "total": "575", "currency_code": "USD" } },
        "updated_at": "2027-01-03T10:00:01Z",
    } })
}

fn adjustment(id: &str, action: &str, status: &str, total: u64, currency: &str) -> Value {
    json!({
        "id": id,
        "action": action,
        "transaction_id": TRANSACTION,
        "status": status,
        "totals": { "total": total.to_string(), "currency_code": currency },
        "created_at": "2027-01-04T10:00:00Z",
        "updated_at": "2027-01-04T10:00:00Z",
    })
}

/// A Paddle whose API answers with this transaction and these adjustments, and nothing else.
fn paddle_with(transaction: Value, adjustments: &[Value]) -> HttpFake {
    client::fake()
        .with("sandbox-api.paddle.com/transactions/*", transaction)
        .with(
            "sandbox-api.paddle.com/adjustments*",
            json!({ "data": adjustments, "meta": { "pagination": { "per_page": 50, "has_more": false } } }),
        )
        .prevent_stray_requests()
}

/// A draft invitation's pending order for Basic, with its transaction made.
async fn order_for(invitation: &Invitation) -> laravel::Result<Order> {
    Order::factory()
        .for_invitation(invitation)
        .state(|order, _| order.paddle_transaction_id(Some(TRANSACTION.to_string())))
        .create()
        .await
}

async fn draft() -> laravel::Result<Invitation> {
    Invitation::factory()
        .state(|invitation, _| invitation.status(InvitationStatus::Draft))
        .create()
        .await
}

async fn fresh(order: &Order) -> laravel::Result<Order> {
    Ok(Order::find(order.id).await?.expect("orders are never deleted"))
}

async fn events() -> laravel::Result<Vec<PaymentEvent>> {
    PaymentEvent::query().order_by(PaymentEvent::id.asc()).get().await
}

#[test]
fn only_paddles_own_signature_of_the_exact_body_counts() {
    let body = r#"{"event_id":"evt_01made"}"#;
    let signed = signature(SECRET, "1798800000", body);

    assert!(paddle::signed(SECRET, &signed, body.as_bytes()));
    assert!(paddle::signed(
        SECRET,
        &format!("ts=1798800000;h1={};{}", "00".repeat(32), &signed[14..]),
        body.as_bytes()
    ));
    assert!(!paddle::signed(SECRET, &signed, br#"{"event_id":"evt_02made"}"#));
    assert!(!paddle::signed("another-secret", &signed, body.as_bytes()));
    assert!(!paddle::signed(
        SECRET,
        &signed.replace("1798800000", "1798800001"),
        body.as_bytes()
    ));
    assert!(!paddle::signed(SECRET, &signed[14..], body.as_bytes()), "no timestamp");
    assert!(!paddle::signed(SECRET, "ts=1798800000;h1=not-hex", body.as_bytes()));
    assert!(!paddle::signed(SECRET, "", body.as_bytes()));
}

#[laravel::test]
async fn without_a_secret_nothing_is_received(app: Application) -> laravel::Result<()> {
    let http = client::fake().prevent_stray_requests();
    let body = event(
        "evt_01made",
        "transaction.completed",
        TRANSACTION,
        "2027-01-03T10:00:00Z",
    );

    app.post(WEBHOOK)
        .header("paddle-signature", signature("", "1798800000", &body))
        .body(body)
        .await
        .assert_status(503);

    http.assert_nothing_sent();
    assert!(events().await?.is_empty());

    Ok(())
}

#[laravel::test(app = with_paddle)]
async fn an_unsigned_event_is_refused_before_anything_is_read(app: Application) -> laravel::Result<()> {
    let http = client::fake().prevent_stray_requests();
    let order = order_for(&draft().await?).await?;
    let body = event(
        "evt_01made",
        "transaction.completed",
        TRANSACTION,
        "2027-01-03T10:00:00Z",
    );

    app.post(WEBHOOK).body(body.clone()).await.assert_status(401);
    app.post(WEBHOOK)
        .header("paddle-signature", signature("a-guess", "1798800000", &body))
        .body(body)
        .await
        .assert_status(401);

    http.assert_nothing_sent();
    assert!(events().await?.is_empty());
    assert_eq!(fresh(&order).await?.status, OrderStatus::Pending);

    Ok(())
}

#[laravel::test(app = with_paddle)]
async fn the_webhook_is_at_the_platforms_host_only(app: Application) -> laravel::Result<()> {
    let _http = client::fake().prevent_stray_requests();
    let invitation = Invitation::factory().create().await?;
    let body = event("evt_01made", "transaction.updated", TRANSACTION, "2027-01-03T10:00:00Z");

    app.post(app::testing::at(&invitation, WEBHOOK))
        .header("paddle-signature", signature(SECRET, "1798800000", &body))
        .body(body)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test(app = with_paddle)]
async fn a_payment_paddle_confirms_activates_the_package_once(app: Application) -> laravel::Result<()> {
    let invitation = draft().await?;
    let order = order_for(&invitation).await?;
    let http = paddle_with(transaction(&order, "completed", 500), &[]);

    deliver(
        &app,
        &event("evt_01made", "transaction.paid", TRANSACTION, "2027-01-03T10:00:00Z"),
    )
    .await
    .assert_ok();

    let paid = fresh(&order).await?;
    assert_eq!(paid.status, OrderStatus::Paid);
    assert_eq!(paid.problem, None);
    assert!(paid.activated_at.is_some());
    assert_eq!(
        (paid.paddle_total, paid.paddle_tax, paid.paddle_currency.as_deref()),
        (Some(575), Some(75), Some("USD")),
        "tax on top is kept, and is no problem"
    );
    let entitlement = Entitlement::active_for(&invitation).await?.expect("Basic is active");
    assert_eq!(paid.entitlement_id, Some(entitlement.id));
    assert_eq!(entitlement.source, EntitlementSource::Order);
    assert_eq!(entitlement.paid, 500);
    assert_eq!(entitlement.package().slug, "basic");
    assert!(entitlement.note.contains(&format!("Order {}", order.id)) && entitlement.note.contains(TRANSACTION));
    http.assert_sent(|request| request.url().ends_with(&format!("/transactions/{TRANSACTION}")));

    // `completed` follows `paid`, and Paddle delivers the first again: neither activates anything more.
    for (id, event_type) in [
        ("evt_02made", "transaction.completed"),
        ("evt_01made", "transaction.paid"),
    ] {
        deliver(&app, &event(id, event_type, TRANSACTION, "2027-01-03T10:00:02Z"))
            .await
            .assert_ok();
    }

    let entitlements = Entitlement::query()
        .filter(Entitlement::invitation_id.eq(invitation.id))
        .count()
        .await?;
    assert_eq!(entitlements, 1);
    let kept = events().await?;
    assert_eq!(
        kept.iter()
            .map(|event| (event.paddle_event_id.as_str(), event.outcome, event.order_id))
            .collect::<Vec<_>>(),
        [
            ("evt_01made", PaymentEventOutcome::Applied, Some(order.id)),
            ("evt_02made", PaymentEventOutcome::Stale, Some(order.id)),
        ]
    );

    Ok(())
}

#[laravel::test(app = with_paddle)]
async fn the_events_own_word_is_never_enough(app: Application) -> laravel::Result<()> {
    let invitation = draft().await?;
    let order = order_for(&invitation).await?;
    // The event says completed; Paddle's API says the transaction is still waiting to be paid.
    let _http = paddle_with(transaction(&order, "ready", 500), &[]);

    deliver(
        &app,
        &event(
            "evt_01made",
            "transaction.completed",
            TRANSACTION,
            "2027-01-03T10:00:00Z",
        ),
    )
    .await
    .assert_ok();

    assert_eq!(fresh(&order).await?.status, OrderStatus::Pending);
    assert!(Entitlement::active_for(&invitation).await?.is_none());

    Ok(())
}

#[laravel::test(app = with_paddle)]
async fn while_paddle_doesnt_answer_the_event_waits_for_its_next_delivery(app: Application) -> laravel::Result<()> {
    let invitation = draft().await?;
    let order = order_for(&invitation).await?;
    let body = event(
        "evt_01made",
        "transaction.completed",
        TRANSACTION,
        "2027-01-03T10:00:00Z",
    );
    {
        let _down = client::fake()
            .with("sandbox-api.paddle.com/*", client::response().status(500))
            .prevent_stray_requests();

        deliver(&app, &body).await.assert_status(503);
    }
    assert!(
        events().await?.is_empty(),
        "so the next delivery isn't taken for a repeat"
    );
    assert_eq!(fresh(&order).await?.status, OrderStatus::Pending);

    let _http = paddle_with(transaction(&order, "completed", 500), &[]);
    deliver(&app, &body).await.assert_ok();

    assert_eq!(fresh(&order).await?.status, OrderStatus::Paid);
    assert!(Entitlement::active_for(&invitation).await?.is_some());

    Ok(())
}

#[laravel::test(app = with_paddle)]
async fn a_failed_payment_can_be_tried_again_and_never_undoes_a_paid_one(app: Application) -> laravel::Result<()> {
    let invitation = draft().await?;
    let order = order_for(&invitation).await?;
    {
        let _http = paddle_with(transaction(&order, "ready", 500), &[]);
        deliver(
            &app,
            &event(
                "evt_01made",
                "transaction.payment_failed",
                TRANSACTION,
                "2027-01-03T10:00:00Z",
            ),
        )
        .await
        .assert_ok();
    }
    assert_eq!(fresh(&order).await?.status, OrderStatus::Failed);
    assert!(Entitlement::active_for(&invitation).await?.is_none());

    let _http = paddle_with(transaction(&order, "completed", 500), &[]);
    deliver(
        &app,
        &event(
            "evt_02made",
            "transaction.completed",
            TRANSACTION,
            "2027-01-03T10:05:00Z",
        ),
    )
    .await
    .assert_ok();
    // The failure's event, arriving late.
    deliver(
        &app,
        &event(
            "evt_03made",
            "transaction.payment_failed",
            TRANSACTION,
            "2027-01-03T10:01:00Z",
        ),
    )
    .await
    .assert_ok();

    assert_eq!(fresh(&order).await?.status, OrderStatus::Paid);
    assert_eq!(events().await?.last().unwrap().outcome, PaymentEventOutcome::Stale);

    Ok(())
}

#[laravel::test(app = with_paddle)]
async fn a_cancelled_transaction_cancels_the_order(app: Application) -> laravel::Result<()> {
    let order = order_for(&draft().await?).await?;
    let _http = paddle_with(transaction(&order, "canceled", 500), &[]);

    deliver(
        &app,
        &event(
            "evt_01made",
            "transaction.canceled",
            TRANSACTION,
            "2027-01-03T10:00:00Z",
        ),
    )
    .await
    .assert_ok();

    assert_eq!(fresh(&order).await?.status, OrderStatus::Cancelled);

    Ok(())
}

#[laravel::test(app = with_paddle)]
async fn a_transaction_that_isnt_what_was_ordered_never_activates(app: Application) -> laravel::Result<()> {
    let invitation = draft().await?;
    let order = order_for(&invitation).await?;
    // Paid, at a fifth of the price.
    let _http = paddle_with(transaction(&order, "completed", 100), &[]);

    deliver(
        &app,
        &event(
            "evt_01made",
            "transaction.completed",
            TRANSACTION,
            "2027-01-03T10:00:00Z",
        ),
    )
    .await
    .assert_ok();

    let paid = fresh(&order).await?;
    assert_eq!(
        (paid.status, paid.problem),
        (OrderStatus::Paid, Some(OrderProblem::Items))
    );
    assert!(paid.activated_at.is_none());
    assert!(Entitlement::active_for(&invitation).await?.is_none());
    assert_eq!(events().await?[0].outcome, PaymentEventOutcome::Problem);

    Ok(())
}

#[laravel::test(app = with_paddle)]
async fn an_order_created_by_a_catalog_price_is_paid_by_that_price_only(app: Application) -> laravel::Result<()> {
    let invitation = draft().await?;
    let mut order = order_for(&invitation).await?;
    update!(order {
        paddle_price_id: Some("pri_another".to_string())
    })
    .await?;
    let _http = paddle_with(transaction(&order, "completed", 500), &[]);

    deliver(
        &app,
        &event(
            "evt_01made",
            "transaction.completed",
            TRANSACTION,
            "2027-01-03T10:00:00Z",
        ),
    )
    .await
    .assert_ok();

    assert_eq!(fresh(&order).await?.problem, Some(OrderProblem::Items));
    assert!(Entitlement::active_for(&invitation).await?.is_none());

    Ok(())
}

#[laravel::test(app = with_paddle)]
async fn a_payment_whose_quote_no_longer_holds_is_kept_for_the_operator(app: Application) -> laravel::Result<()> {
    let mut invitation = draft().await?;
    let order = order_for(&invitation).await?;
    // Between ordering and paying, the operator granted Standard by hand.
    let standard = Package::find_by_slug("standard").await?.expect("Standard is sold");
    Entitlement::grant(&mut invitation, &standard, 1_500, "By hand")
        .await?
        .expect("a new invitation has no package");
    let _http = paddle_with(transaction(&order, "completed", 500), &[]);

    deliver(
        &app,
        &event(
            "evt_01made",
            "transaction.completed",
            TRANSACTION,
            "2027-01-03T10:00:00Z",
        ),
    )
    .await
    .assert_ok();

    let paid = fresh(&order).await?;
    assert_eq!(
        (paid.status, paid.problem),
        (OrderStatus::Paid, Some(OrderProblem::NotActivated)),
        "the payment is never lost silently"
    );
    assert_eq!(paid.entitlement_id, None);
    let active = Entitlement::active_for(&invitation).await?.expect("Standard stays");
    assert_eq!(active.package().slug, "standard");

    Ok(())
}

#[laravel::test(app = with_paddle)]
async fn a_payment_on_a_cancelled_order_is_applied_and_listed(app: Application) -> laravel::Result<()> {
    let invitation = draft().await?;
    let mut order = order_for(&invitation).await?;
    update!(order {
        status: OrderStatus::Cancelled
    })
    .await?;
    let _http = paddle_with(transaction(&order, "completed", 500), &[]);

    deliver(
        &app,
        &event(
            "evt_01made",
            "transaction.completed",
            TRANSACTION,
            "2027-01-03T10:00:00Z",
        ),
    )
    .await
    .assert_ok();

    let paid = fresh(&order).await?;
    assert_eq!(
        (paid.status, paid.problem),
        (OrderStatus::Paid, Some(OrderProblem::PaidAfterCancel))
    );
    assert!(paid.activated_at.is_some(), "its quote still held, so it is activated");

    Ok(())
}

#[laravel::test(app = with_paddle)]
async fn an_upgrades_payment_replaces_the_package_it_was_quoted_against(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().with_package("basic").create().await?;
    let basic = Entitlement::active_for(&invitation).await?.expect("Basic is active");
    let standard = Package::find_by_slug("standard").await?.expect("Standard is sold");
    let snapshot = standard.snapshot();
    let order = Order::factory()
        .for_invitation(&invitation)
        .state(move |order, _| {
            order
                .package_id(standard.id)
                .snapshot(snapshot.clone())
                .due(1_000u64)
                .charged_amount(1_000u64)
                .replaces_id(Some(basic.id))
                .replaces_reason(Some(EntitlementEnd::Upgraded))
                .paddle_transaction_id(Some(TRANSACTION.to_string()))
        })
        .create()
        .await?;
    let _http = paddle_with(transaction(&order, "completed", 1_000), &[]);

    deliver(
        &app,
        &event(
            "evt_01made",
            "transaction.completed",
            TRANSACTION,
            "2027-01-03T10:00:00Z",
        ),
    )
    .await
    .assert_ok();

    let active = Entitlement::active_for(&invitation).await?.expect("Standard is active");
    assert_eq!((active.package().slug.as_str(), active.paid), ("standard", 1_000));
    assert_eq!(
        active.started_at, basic.started_at,
        "the period still counts from the first start"
    );
    let replaced = Entitlement::find(basic.id).await?.expect("Basic's row stays");
    assert_eq!(replaced.end_reason, Some(EntitlementEnd::Upgraded));
    assert_eq!(fresh(&order).await?.problem, None);

    Ok(())
}

#[laravel::test(app = with_paddle)]
async fn an_event_for_no_order_is_kept_and_changes_nothing(app: Application) -> laravel::Result<()> {
    let order = order_for(&draft().await?).await?;
    let mut another = transaction(&order, "completed", 500);
    another["data"]["id"] = json!("txn_02made");
    let _http = paddle_with(another, &[]);

    deliver(
        &app,
        &event(
            "evt_01made",
            "transaction.completed",
            "txn_02made",
            "2027-01-03T10:00:00Z",
        ),
    )
    .await
    .assert_ok();

    assert_eq!(fresh(&order).await?.status, OrderStatus::Pending);
    let kept = events().await?;
    assert_eq!(
        (kept[0].outcome, kept[0].order_id),
        (PaymentEventOutcome::Problem, None)
    );

    Ok(())
}

#[laravel::test(app = with_paddle)]
async fn a_transaction_that_names_another_order_isnt_this_orders(app: Application) -> laravel::Result<()> {
    let invitation = draft().await?;
    let order = order_for(&invitation).await?;
    let mut forged = transaction(&order, "completed", 500);
    forged["data"]["custom_data"]["order_id"] = json!((order.id + 1).to_string());
    let _http = paddle_with(forged, &[]);

    deliver(
        &app,
        &event(
            "evt_01made",
            "transaction.completed",
            TRANSACTION,
            "2027-01-03T10:00:00Z",
        ),
    )
    .await
    .assert_ok();

    assert_eq!(fresh(&order).await?.status, OrderStatus::Pending);
    assert!(Entitlement::active_for(&invitation).await?.is_none());

    Ok(())
}

#[laravel::test(app = with_paddle)]
async fn other_events_are_kept_and_read_nothing_from_paddle(app: Application) -> laravel::Result<()> {
    let http = client::fake().prevent_stray_requests();

    deliver(
        &app,
        &event("evt_01made", "transaction.updated", TRANSACTION, "2027-01-03T10:00:00Z"),
    )
    .await
    .assert_ok();

    http.assert_nothing_sent();
    let kept = events().await?;
    assert_eq!(kept[0].outcome, PaymentEventOutcome::Ignored);
    assert_eq!(kept[0].event_type, "transaction.updated");

    Ok(())
}

/// A published invitation whose order for Basic was paid and activated through the webhook.
async fn paid(app: &Application) -> laravel::Result<(Invitation, Order)> {
    let mut invitation = draft().await?;
    let order = order_for(&invitation).await?;
    let _http = paddle_with(transaction(&order, "completed", 500), &[]);
    deliver(
        app,
        &event(
            "evt_00paid",
            "transaction.completed",
            TRANSACTION,
            "2027-01-03T10:00:00Z",
        ),
    )
    .await
    .assert_ok();
    invitation.move_to(InvitationStatus::Published).await?;

    Ok((invitation, fresh(&order).await?))
}

#[laravel::test(app = with_paddle)]
async fn an_approved_refund_in_full_ends_the_package_the_order_bought(app: Application) -> laravel::Result<()> {
    let (invitation, order) = paid(&app).await?;
    let waiting = [adjustment("adj_01made", "refund", "pending_approval", 500, "USD")];
    {
        let _http = paddle_with(transaction(&order, "completed", 500), &waiting);
        deliver(
            &app,
            &event("evt_01made", "adjustment.created", "adj_01made", "2027-01-04T10:00:00Z"),
        )
        .await
        .assert_ok();
    }
    assert_eq!(
        fresh(&order).await?.status,
        OrderStatus::Paid,
        "until Paddle approves it"
    );
    assert!(Entitlement::active_for(&invitation).await?.is_some());

    let approved = [adjustment("adj_01made", "refund", "approved", 500, "USD")];
    let _http = paddle_with(transaction(&order, "completed", 500), &approved);
    deliver(
        &app,
        &event("evt_02made", "adjustment.updated", "adj_01made", "2027-01-04T11:00:00Z"),
    )
    .await
    .assert_ok();

    let refunded = fresh(&order).await?;
    assert_eq!(
        (refunded.status, refunded.refunded_charged, refunded.problem),
        (OrderStatus::Refunded, 500, None)
    );
    assert!(Entitlement::active_for(&invitation).await?.is_none());
    let ended = Entitlement::find(order.entitlement_id.unwrap()).await?.unwrap();
    assert_eq!(ended.end_reason, Some(EntitlementEnd::Refunded));
    let invitation = Invitation::find(invitation.id).await?.unwrap();
    assert_eq!(
        invitation.status,
        InvitationStatus::Unpublished,
        "unpublished, and nothing deleted"
    );

    Ok(())
}

#[laravel::test(app = with_paddle)]
async fn a_partial_refund_is_recorded_once_and_ends_nothing(app: Application) -> laravel::Result<()> {
    let (invitation, order) = paid(&app).await?;
    let partial = [adjustment("adj_01made", "refund", "approved", 200, "USD")];
    let _http = paddle_with(transaction(&order, "completed", 500), &partial);

    // Paddle tells of the same approved adjustment twice, as created and as updated.
    for (id, event_type) in [
        ("evt_01made", "adjustment.created"),
        ("evt_02made", "adjustment.updated"),
    ] {
        deliver(&app, &event(id, event_type, "adj_01made", "2027-01-04T10:00:00Z"))
            .await
            .assert_ok();
    }

    let order = fresh(&order).await?;
    assert_eq!((order.status, order.refunded_charged), (OrderStatus::Paid, 200));
    assert!(Entitlement::active_for(&invitation).await?.is_some());

    Ok(())
}

#[laravel::test(app = with_paddle)]
async fn a_refund_of_a_package_since_replaced_ends_nothing_and_is_listed(app: Application) -> laravel::Result<()> {
    let (mut invitation, order) = paid(&app).await?;
    let premium = Package::find_by_slug("premium").await?.expect("Premium is sold");
    Entitlement::grant(&mut invitation, &premium, 2_000, "Upgraded by hand")
        .await?
        .expect("Premium is an upgrade from Basic");
    let approved = [adjustment("adj_01made", "refund", "approved", 500, "USD")];
    let _http = paddle_with(transaction(&order, "completed", 500), &approved);

    deliver(
        &app,
        &event("evt_01made", "adjustment.updated", "adj_01made", "2027-01-04T10:00:00Z"),
    )
    .await
    .assert_ok();

    let refunded = fresh(&order).await?;
    assert_eq!(
        (refunded.status, refunded.problem),
        (OrderStatus::Refunded, Some(OrderProblem::RefundOfReplaced))
    );
    let active = Entitlement::active_for(&invitation).await?.expect("Premium stays");
    assert_eq!(active.package().slug, "premium");

    Ok(())
}

#[laravel::test(app = with_paddle)]
async fn a_chargeback_ends_the_package_and_its_reversal_is_left_to_the_operator(
    app: Application,
) -> laravel::Result<()> {
    let (invitation, order) = paid(&app).await?;
    let mut adjustments = vec![adjustment("adj_01made", "chargeback", "approved", 575, "USD")];
    {
        let _http = paddle_with(transaction(&order, "completed", 500), &adjustments);
        deliver(
            &app,
            &event("evt_01made", "adjustment.created", "adj_01made", "2027-01-04T10:00:00Z"),
        )
        .await
        .assert_ok();
    }
    let charged_back = fresh(&order).await?;
    assert_eq!(
        (charged_back.status, charged_back.problem),
        (OrderStatus::Refunded, Some(OrderProblem::Chargeback))
    );
    assert!(Entitlement::active_for(&invitation).await?.is_none());

    adjustments.push(adjustment("adj_02made", "chargeback_reverse", "approved", 575, "USD"));
    let _http = paddle_with(transaction(&order, "completed", 500), &adjustments);
    deliver(
        &app,
        &event("evt_02made", "adjustment.created", "adj_02made", "2027-01-05T10:00:00Z"),
    )
    .await
    .assert_ok();

    let reversed = fresh(&order).await?;
    assert_eq!(
        (reversed.status, reversed.problem),
        (OrderStatus::Refunded, Some(OrderProblem::ChargebackReverse))
    );
    assert!(
        Entitlement::active_for(&invitation).await?.is_none(),
        "nothing is granted again by itself"
    );

    Ok(())
}

#[laravel::test(app = with_paddle)]
async fn a_refund_in_another_currency_is_listed_and_never_compared(app: Application) -> laravel::Result<()> {
    let (invitation, order) = paid(&app).await?;
    // 19 riyals, which as a bare number is more than the 500 cents charged.
    let foreign = [adjustment("adj_01made", "refund", "approved", 1_900, "SAR")];
    let _http = paddle_with(transaction(&order, "completed", 500), &foreign);

    deliver(
        &app,
        &event("evt_01made", "adjustment.updated", "adj_01made", "2027-01-04T10:00:00Z"),
    )
    .await
    .assert_ok();

    let order = fresh(&order).await?;
    assert_eq!(
        (order.status, order.refunded_charged, order.problem),
        (OrderStatus::Paid, 0, Some(OrderProblem::RefundCurrency))
    );
    assert!(Entitlement::active_for(&invitation).await?.is_some());

    Ok(())
}

#[laravel::test(app = with_paddle)]
async fn a_refund_heard_of_before_its_payment_applies_both(app: Application) -> laravel::Result<()> {
    let invitation = draft().await?;
    let order = order_for(&invitation).await?;
    let approved = [adjustment("adj_01made", "refund", "approved", 500, "USD")];
    let _http = paddle_with(transaction(&order, "completed", 500), &approved);

    deliver(
        &app,
        &event("evt_01made", "adjustment.created", "adj_01made", "2027-01-04T10:00:00Z"),
    )
    .await
    .assert_ok();

    let order = fresh(&order).await?;
    assert_eq!((order.status, order.refunded_charged), (OrderStatus::Refunded, 500));
    assert!(order.activated_at.is_some());
    assert!(Entitlement::active_for(&invitation).await?.is_none());

    Ok(())
}

#[laravel::test(app = with_paddle)]
async fn only_ids_and_types_are_kept_of_an_event(app: Application) -> laravel::Result<()> {
    let order = order_for(&draft().await?).await?;
    let _http = paddle_with(transaction(&order, "completed", 500), &[]);

    deliver(
        &app,
        &event(
            "evt_01made",
            "transaction.completed",
            TRANSACTION,
            "2027-01-03T10:00:00Z",
        ),
    )
    .await
    .assert_ok();

    let kept = format!("{:?}", events().await?);
    assert!(kept.contains("evt_01made") && kept.contains("transaction.completed"));
    assert!(!kept.contains("buyer@example.test") && !kept.contains("ntf_01made"));

    Ok(())
}
