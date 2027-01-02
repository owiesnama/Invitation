use app::config::services::Paddle;
use app::models::Order;
use app::support::paddle::{
    AdjustmentAction, AdjustmentStatus, Adjustments, Api, Environment, Error, NewPrice, Refund, RefundOf, Sold, Totals,
    TransactionStatus,
};
use laravel::http::Method;
use laravel::http::client::{self, HttpFake, Request};
use laravel::testing::prelude::*;

const KEY: &str = "made-up-api-key";
const SANDBOX: &str = "https://sandbox-api.paddle.com";

fn settings() -> Paddle {
    Paddle {
        environment: Some("sandbox".into()),
        api_key: Some(KEY.into()),
        client_token: Some("made-up-client-token".into()),
        webhook_secret: Some("made-up-webhook-secret".into()),
    }
}

fn one_off() -> Sold {
    Sold::OneOff {
        product_id: "pro_01made".into(),
    }
}

fn api() -> Api {
    Api::new(&settings()).expect("the made-up settings are complete")
}

/// Paddle answers only at the sandbox's API; anything else fails the test.
fn paddle(path: &str, answer: impl Into<client::FakeHandler>) -> HttpFake {
    client::fake()
        .with(&format!("sandbox-api.paddle.com{path}"), answer)
        .prevent_stray_requests()
}

/// Sent with the key as a bearer token, asking for JSON from the pinned API version. Compared without printing it.
fn authorised(request: &Request) -> bool {
    request.header("authorization") == Some(&format!("Bearer {KEY}"))
        && request.has_header("accept", "application/json")
        && request.has_header("paddle-version", "1")
}

fn transaction(order_id: &str, status: &str) -> serde_json::Value {
    json!({
        "data": {
            "id": "txn_01made",
            "status": status,
            "currency_code": "USD",
            "custom_data": { "order_id": order_id },
            "customer_id": "ctm_01made",
            "items": [{
                "quantity": 1,
                "price": {
                    "id": "pri_01made",
                    "unit_price": { "amount": "500", "currency_code": "USD" },
                },
            }],
            "details": {
                "totals": { "subtotal": "435", "tax": "65", "total": "500", "currency_code": "USD" },
                "line_items": [{ "id": "txnitm_01made", "quantity": 1 }],
            },
            "checkout": { "url": "https://marhab.example/pay?_ptxn=txn_01made" },
            "created_at": "2027-01-01T10:00:00.123456Z",
            "updated_at": "2027-01-01T10:00:01.654321Z",
        },
        "meta": { "request_id": "made-up-request" },
    })
}

fn adjustment(id: &str, status: &str) -> serde_json::Value {
    json!({
        "id": id,
        "action": "refund",
        "transaction_id": "txn_01made",
        "status": status,
        "type": "full",
        "currency_code": "USD",
        "totals": { "subtotal": "435", "tax": "65", "total": "500", "currency_code": "USD" },
        "created_at": "2027-01-02T10:00:00.5Z",
        "updated_at": "2027-01-02T10:00:00.5Z",
    })
}

#[test]
fn the_environment_chooses_the_api_and_the_key_is_required() {
    assert_eq!(api().environment(), Environment::Sandbox);
    assert_eq!(Environment::Sandbox.base_url(), SANDBOX);
    assert_eq!(Environment::Live.base_url(), "https://api.paddle.com");

    let live = Paddle {
        environment: Some(" live ".into()),
        ..settings()
    };
    assert_eq!(Api::new(&live).unwrap().environment(), Environment::Live);

    let unset = Paddle {
        environment: Some("production".into()),
        api_key: Some(" ".into()),
        ..settings()
    };
    let error = Api::new(&unset).unwrap_err();
    assert_eq!(
        error,
        Error::NotConfigured(vec!["PADDLE_ENVIRONMENT", "PADDLE_API_KEY"])
    );
    assert_eq!(
        error.to_string(),
        "Paddle isn't configured: PADDLE_ENVIRONMENT, PADDLE_API_KEY unset or unusable"
    );
}

#[test]
fn the_key_is_never_in_debug_output() {
    let shown = format!("{:?}", api());

    assert!(!shown.contains(KEY));
    assert!(shown.contains("[hidden]"));
}

#[laravel::test]
async fn a_test_app_has_no_paddle_to_call(_app: Application) -> laravel::Result<()> {
    assert!(matches!(Api::configured(), Err(Error::NotConfigured(_))));

    Ok(())
}

#[laravel::test]
async fn a_one_off_price_is_one_item_at_the_orders_charged_price_on_the_packages_product(
    _app: Application,
) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    let http = paddle("/transactions", transaction(&order.id.to_string(), "ready"));

    let created = api().create_transaction(&order, &one_off()).await.unwrap();

    assert_eq!(created.id, "txn_01made");
    assert_eq!(created.status, TransactionStatus::Ready);
    assert_eq!(created.order_id(), Some(order.id));
    http.assert_sent_count(1);
    http.assert_sent(|request| {
        let body = request.data();
        let price = &body["items"][0]["price"];
        let address = order.invitation_address.trim_start_matches("https://");

        request.method() == Method::POST
            && request.url() == format!("{SANDBOX}/transactions")
            && authorised(request)
            && body["items"].as_array().map(Vec::len) == Some(1)
            && body["items"][0]["quantity"] == 1
            && price["unit_price"] == json!({ "amount": "500", "currency_code": "USD" })
            && price["tax_mode"] == "internal"
            && price["quantity"] == json!({ "minimum": 1, "maximum": 1 })
            && price["name"] == format!("باقة أساسية لدعوة {address} · Basic package for {address}")
            && price["product_id"] == "pro_01made"
            && price.get("product").is_none()
            && body["items"][0].get("price_id").is_none()
            && body["currency_code"] == "USD"
            && body["custom_data"] == json!({ "order_id": order.id.to_string() })
            && body.get("customer").is_none()
            && body.get("customer_id").is_none()
    });

    Ok(())
}

#[laravel::test]
async fn a_catalog_price_is_sent_by_its_id_alone(_app: Application) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    let http = paddle("/transactions", transaction(&order.id.to_string(), "ready"));
    let sold = Sold::Catalog {
        price_id: "pri_01made".into(),
    };

    api().create_transaction(&order, &sold).await.unwrap();

    http.assert_sent(|request| {
        let body = request.data();

        body["items"] == json!([{ "quantity": 1, "price_id": "pri_01made" }])
            && body["currency_code"] == "USD"
            && body["custom_data"] == json!({ "order_id": order.id.to_string() })
    });

    Ok(())
}

fn listed(items: serde_json::Value, has_more: bool) -> serde_json::Value {
    json!({ "data": items, "meta": { "pagination": { "per_page": 200, "has_more": has_more } } })
}

#[laravel::test]
async fn the_catalogs_active_products_are_read_page_after_page(_app: Application) -> laravel::Result<()> {
    let http = paddle(
        "/products*",
        client::sequence()
            .push(listed(
                json!([
                    { "id": "pro_01", "name": "أساسية · Basic", "status": "active", "custom_data": { "package": "basic" } },
                    { "id": "pro_02", "name": "Made by hand", "status": "active", "custom_data": null },
                ]),
                true,
            ))
            .push(listed(json!([{ "id": "pro_03", "name": "No data", "status": "active" }]), false)),
    );

    let products = api().products().await.unwrap();

    assert_eq!(products.len(), 3);
    assert_eq!(products[0].package(), Some("basic"));
    assert_eq!(products[1].package(), None, "a product made by hand isn't a package's");
    assert_eq!(products[2].package(), None);
    http.assert_sent_count(2);
    http.assert_sent(|request| {
        request.method() == Method::GET
            && authorised(request)
            && request.url().contains("status=active")
            && request.url().contains("per_page=200")
            && !request.url().contains("after=")
    });
    http.assert_sent(|request| request.url().contains("after=pro_02"));

    Ok(())
}

#[laravel::test]
async fn a_catalog_price_is_read_with_the_package_it_sells(_app: Application) -> laravel::Result<()> {
    let _http = paddle(
        "/prices*",
        listed(
            json!([{
                "id": "pri_01",
                "product_id": "pro_03",
                "unit_price": { "amount": "2000", "currency_code": "USD" },
                "tax_mode": "internal",
                "status": "active",
                "custom_data": { "package": "premium", "upgrade_from": "basic" },
            }]),
            false,
        ),
    );

    let prices = api().prices().await.unwrap();

    assert_eq!(prices[0].product_id, "pro_03");
    assert_eq!(prices[0].unit_price.amount, 2_000);
    assert_eq!(prices[0].package(), Some("premium"));
    assert_eq!(prices[0].upgrade_from(), Some("basic"));

    Ok(())
}

#[laravel::test]
async fn a_product_and_its_price_are_created_carrying_the_packages_slug(_app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            "sandbox-api.paddle.com/products",
            json!({ "data": { "id": "pro_01", "name": "مميّزة · Standard", "custom_data": { "package": "standard" } } }),
        )
        .with(
            "sandbox-api.paddle.com/prices",
            json!({ "data": {
                "id": "pri_01",
                "product_id": "pro_01",
                "unit_price": { "amount": "1000", "currency_code": "USD" },
                "tax_mode": "internal",
                "custom_data": { "package": "standard", "upgrade_from": "basic" },
            } }),
        )
        .prevent_stray_requests();

    let product = api().create_product("مميّزة · Standard", "standard").await.unwrap();
    let price = api()
        .create_price(&NewPrice {
            product_id: &product.id,
            description: "Standard, upgrade from Basic",
            amount: 1_000,
            currency: "USD",
            package: "standard",
            upgrade_from: Some("basic"),
        })
        .await
        .unwrap();

    assert_eq!(price.id, "pri_01");
    http.assert_sent(|request| {
        request.method() == Method::POST
            && request.url() == format!("{SANDBOX}/products")
            && authorised(request)
            && request.data()
                == json!({
                    "name": "مميّزة · Standard",
                    "tax_category": "standard",
                    "custom_data": { "package": "standard" },
                })
    });
    http.assert_sent(|request| {
        request.method() == Method::POST
            && request.url() == format!("{SANDBOX}/prices")
            && request.data()
                == json!({
                    "product_id": "pro_01",
                    "name": "Standard, upgrade from Basic",
                    "description": "Standard, upgrade from Basic",
                    "unit_price": { "amount": "1000", "currency_code": "USD" },
                    "tax_mode": "internal",
                    "quantity": { "minimum": 1, "maximum": 1 },
                    "custom_data": { "package": "standard", "upgrade_from": "basic" },
                })
    });

    Ok(())
}

#[laravel::test]
async fn a_price_is_archived_and_a_product_renamed_by_patching_them(_app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            "sandbox-api.paddle.com/prices/pri_01",
            json!({ "data": {
                "id": "pri_01",
                "product_id": "pro_01",
                "unit_price": { "amount": "500", "currency_code": "USD" },
                "status": "archived",
            } }),
        )
        .with(
            "sandbox-api.paddle.com/products/pro_01",
            json!({ "data": { "id": "pro_01", "name": "أولى · First" } }),
        )
        .prevent_stray_requests();

    api().archive_price("pri_01").await.unwrap();
    api().rename_product("pro_01", "أولى · First").await.unwrap();

    http.assert_sent(|request| {
        request.method() == Method::PATCH
            && request.url() == format!("{SANDBOX}/prices/pri_01")
            && request.data() == json!({ "status": "archived" })
    });
    http.assert_sent(|request| {
        request.method() == Method::PATCH
            && request.url() == format!("{SANDBOX}/products/pro_01")
            && request.data() == json!({ "name": "أولى · First" })
    });

    Ok(())
}

#[laravel::test]
async fn a_transaction_is_read_with_its_totals_and_line_items(_app: Application) -> laravel::Result<()> {
    let http = paddle("/transactions/txn_01made", transaction("42", "completed"));

    let read = api().transaction("txn_01made").await.unwrap();

    assert_eq!(read.status, TransactionStatus::Completed);
    assert_eq!(read.order_id(), Some(42));
    assert_eq!(read.items.len(), 1);
    assert_eq!(read.items[0].quantity, 1);
    assert_eq!(read.items[0].price.unit_price.amount, 500);
    assert_eq!(read.items[0].price.unit_price.currency_code, "USD");
    let details = read.details.unwrap();
    assert_eq!(
        details.totals,
        Totals {
            total: 500,
            tax: 65,
            currency_code: "USD".into(),
        }
    );
    assert_eq!(details.line_items[0].id, "txnitm_01made");
    assert_eq!(read.updated_at.to_string(), "2027-01-01T10:00:01.654321Z");
    assert_eq!(
        read.checkout.and_then(|checkout| checkout.url).as_deref(),
        Some("https://marhab.example/pay?_ptxn=txn_01made")
    );
    http.assert_sent(|request| {
        request.method() == Method::GET
            && request.url() == format!("{SANDBOX}/transactions/txn_01made")
            && authorised(request)
    });

    Ok(())
}

#[laravel::test]
async fn an_id_is_one_path_segment(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("*", 404).prevent_stray_requests();

    let _ = api().transaction("txn_1/../../adjustments").await;

    http.assert_sent(|request| request.url() == format!("{SANDBOX}/transactions/txn_1%2F..%2F..%2Fadjustments"));

    Ok(())
}

#[laravel::test]
async fn an_order_id_written_as_a_number_is_read_too(_app: Application) -> laravel::Result<()> {
    let mut answer = transaction("0", "paid");
    answer["data"]["custom_data"] = json!({ "order_id": 7 });
    let _http = paddle("/transactions/txn_01made", answer);

    let read = api().transaction("txn_01made").await.unwrap();

    assert_eq!(read.status, TransactionStatus::Paid);
    assert_eq!(read.order_id(), Some(7));

    Ok(())
}

#[laravel::test]
async fn a_transaction_is_cancelled_by_its_status(_app: Application) -> laravel::Result<()> {
    let http = paddle("/transactions/txn_01made", transaction("42", "canceled"));

    let cancelled = api().cancel_transaction("txn_01made").await.unwrap();

    assert_eq!(cancelled.status, TransactionStatus::Canceled);
    http.assert_sent(|request| {
        request.method() == Method::PATCH
            && request.url() == format!("{SANDBOX}/transactions/txn_01made")
            && authorised(request)
            && request.data() == json!({ "status": "canceled" })
    });

    Ok(())
}

#[laravel::test]
async fn the_invoice_is_a_link_paddle_gives(_app: Application) -> laravel::Result<()> {
    let http = paddle(
        "/transactions/txn_01made/invoice",
        json!({ "data": { "url": "https://invoices.example/txn_01made.pdf" } }),
    );

    let url = api().invoice_url("txn_01made").await.unwrap();

    assert_eq!(url, "https://invoices.example/txn_01made.pdf");
    http.assert_sent(|request| {
        request.method() == Method::GET
            && request.url() == format!("{SANDBOX}/transactions/txn_01made/invoice")
            && authorised(request)
    });

    Ok(())
}

#[laravel::test]
async fn adjustments_are_listed_by_transaction_a_page_at_a_time(_app: Application) -> laravel::Result<()> {
    let http = paddle(
        "/adjustments*",
        json!({
            "data": [adjustment("adj_01made", "approved")],
            "meta": { "pagination": { "per_page": 50, "has_more": true } },
        }),
    );

    let filter = Adjustments {
        transaction_ids: vec!["txn_01made", "txn_02made"],
        action: Some(AdjustmentAction::Refund),
        after: Some("adj_00made"),
        per_page: Some(1),
        ..Adjustments::default()
    };
    let page = api().adjustments(&filter).await.unwrap();

    assert!(page.has_more);
    let [adjustment] = page.items.try_into().unwrap();
    assert_eq!(adjustment.action, AdjustmentAction::Refund);
    assert_eq!(adjustment.status, AdjustmentStatus::Approved);
    assert_eq!(adjustment.transaction_id, "txn_01made");
    assert_eq!(adjustment.totals.total, 500);
    assert_eq!(adjustment.totals.currency_code, "USD");
    http.assert_sent(|request| {
        request.method() == Method::GET
            && request.url()
                == format!(
                    "{SANDBOX}/adjustments?transaction_id=txn_01made%2Ctxn_02made&action=refund&after=adj_00made\
                     &per_page=1&order_by=id%5BASC%5D"
                )
            && authorised(request)
    });

    Ok(())
}

#[laravel::test]
async fn one_adjustment_is_read_by_its_id(_app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            "sandbox-api.paddle.com/adjustments?id=adj_01made&*",
            json!({
                "data": [adjustment("adj_01made", "pending_approval")],
                "meta": { "pagination": { "per_page": 50, "has_more": false } },
            }),
        )
        .with(
            "sandbox-api.paddle.com/adjustments?id=adj_gone&*",
            json!({ "data": [], "meta": { "pagination": { "per_page": 50, "has_more": false } } }),
        )
        .prevent_stray_requests();

    let found = api().adjustment("adj_01made").await.unwrap().unwrap();
    let missing = api().adjustment("adj_gone").await.unwrap();

    assert_eq!(found.status, AdjustmentStatus::PendingApproval);
    assert!(missing.is_none());
    http.assert_sent_count(2);

    Ok(())
}

#[laravel::test]
async fn a_refund_is_asked_for_the_whole_transaction(_app: Application) -> laravel::Result<()> {
    let http = paddle(
        "/adjustments",
        json!({ "data": adjustment("adj_01made", "pending_approval") }),
    );

    let refund = Refund {
        transaction_id: "txn_01made",
        reason: "Asked within the refund window",
        of: RefundOf::Whole,
    };
    let asked = api().refund(&refund).await.unwrap();

    assert_eq!(asked.id, "adj_01made");
    assert_eq!(asked.status, AdjustmentStatus::PendingApproval);
    http.assert_sent(|request| {
        request.method() == Method::POST
            && request.url() == format!("{SANDBOX}/adjustments")
            && authorised(request)
            && request.data()
                == json!({
                    "action": "refund",
                    "transaction_id": "txn_01made",
                    "reason": "Asked within the refund window",
                    "type": "full",
                })
    });

    Ok(())
}

#[laravel::test]
async fn a_partial_refund_names_the_line_item_and_the_amount(_app: Application) -> laravel::Result<()> {
    let http = paddle(
        "/adjustments",
        json!({ "data": adjustment("adj_01made", "pending_approval") }),
    );

    let refund = Refund {
        transaction_id: "txn_01made",
        reason: "Part of the fee",
        of: RefundOf::Part {
            item_id: "txnitm_01made",
            amount: 1000,
        },
    };
    api().refund(&refund).await.unwrap();

    http.assert_sent(|request| {
        request.data()
            == json!({
                "action": "refund",
                "transaction_id": "txn_01made",
                "reason": "Part of the fee",
                "type": "partial",
                "items": [{ "item_id": "txnitm_01made", "type": "partial", "amount": "1000" }],
            })
    });

    Ok(())
}

#[laravel::test]
async fn a_refusal_keeps_paddles_code_and_nothing_secret(_app: Application) -> laravel::Result<()> {
    let _http = paddle(
        "/transactions/txn_01made",
        client::response().status(400).json(json!({
            "error": {
                "type": "request_error",
                "code": "transaction_immutable",
                "detail": "The transaction can no longer be changed",
            },
            "meta": { "request_id": "made-up-request" },
        })),
    );

    let error = api().cancel_transaction("txn_01made").await.unwrap_err();

    assert_eq!(
        error,
        Error::Refused {
            status: 400,
            code: "transaction_immutable".into(),
            detail: "The transaction can no longer be changed".into(),
        }
    );
    assert!(!error.to_string().contains(KEY));
    assert!(!format!("{error:?}").contains(KEY));

    Ok(())
}

#[laravel::test]
async fn an_answer_without_paddles_error_is_still_a_refusal(_app: Application) -> laravel::Result<()> {
    let _http = paddle("/transactions/txn_01made", 502);

    let error = api().transaction("txn_01made").await.unwrap_err();

    assert_eq!(
        error,
        Error::Refused {
            status: 502,
            code: String::new(),
            detail: String::new(),
        }
    );

    Ok(())
}

#[laravel::test]
async fn no_answer_is_unreachable_and_names_only_the_host(_app: Application) -> laravel::Result<()> {
    let _http = paddle("/transactions/txn_01made", client::failed_connection());

    let error = api().transaction("txn_01made").await.unwrap_err();

    let Error::Unreachable(reason) = &error else {
        panic!("expected Paddle to be unreachable, got {error}");
    };
    assert!(reason.contains("sandbox-api.paddle.com"));
    assert!(!reason.contains("txn_01made"));
    assert!(!reason.contains(KEY));

    Ok(())
}

#[laravel::test]
async fn an_answer_that_isnt_a_transaction_is_unreadable(_app: Application) -> laravel::Result<()> {
    let _http = paddle("/transactions/txn_01made", json!({ "data": { "id": "txn_01made" } }));

    let error = api().transaction("txn_01made").await.unwrap_err();

    let Error::Unreadable(reason) = &error else {
        panic!("expected an unreadable answer, got {error}");
    };
    assert!(reason.contains("missing field `status`"), "{reason}");

    Ok(())
}

#[laravel::test]
async fn a_list_without_its_pagination_is_unreadable(_app: Application) -> laravel::Result<()> {
    let _http = paddle(
        "/adjustments*",
        json!({ "data": [adjustment("adj_01made", "approved")] }),
    );

    let error = api().adjustments(&Adjustments::default()).await.unwrap_err();

    assert!(
        matches!(&error, Error::Unreadable(reason) if reason.contains("missing field `meta`")),
        "{error}"
    );

    Ok(())
}

#[laravel::test]
async fn a_value_paddle_sent_is_left_out_of_the_reason(_app: Application) -> laravel::Result<()> {
    let mut answer = transaction("42", "paid");
    answer["data"]["details"]["totals"]["total"] = json!("not-an-amount");
    let _http = paddle("/transactions/txn_01made", answer);

    let error = api().transaction("txn_01made").await.unwrap_err();

    let Error::Unreadable(reason) = &error else {
        panic!("expected an unreadable answer, got {error}");
    };
    assert!(!reason.contains("not-an-amount"), "{reason}");
    assert!(reason.contains("line 1 column"), "{reason}");

    Ok(())
}

#[laravel::test]
async fn a_refusal_names_the_fields_paddle_refused_within_200_characters(_app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with(
            "sandbox-api.paddle.com/transactions",
            client::response().status(400).json(json!({
                "error": {
                    "code": "bad_request",
                    "detail": "Invalid request.",
                    "errors": [
                        { "field": "items[0].price.unit_price.currency_code", "message": "not supported" },
                        { "field": "items[0].price.name", "message": "too long" },
                    ],
                },
            })),
        )
        .with(
            "sandbox-api.paddle.com/transactions/txn_01made",
            client::response().status(400).json(json!({
                "error": { "code": "bad_request", "detail": "x".repeat(300) },
            })),
        )
        .prevent_stray_requests();
    let order = Order::factory().create().await?;

    let fields = api().create_transaction(&order, &one_off()).await.unwrap_err();
    let long = api().cancel_transaction("txn_01made").await.unwrap_err();

    assert!(matches!(&fields, Error::Refused { detail, .. } if detail
        == "Invalid request.; items[0].price.unit_price.currency_code: not supported; items[0].price.name: too long"));
    assert!(matches!(&long, Error::Refused { detail, .. } if detail.chars().count() == 200));

    Ok(())
}

/// A request Paddle doesn't answer in time, against a socket that never replies.
#[laravel::test]
async fn no_answer_in_time_is_timed_out(_app: Application) -> laravel::Result<()> {
    let silent = std::net::TcpListener::bind("127.0.0.1:0")?;
    let url = format!("http://{}/transactions", silent.local_addr()?);

    let sent = client::get(url).timeout(200.milliseconds()).send().await;

    assert_eq!(Error::from(sent.unwrap_err()), Error::TimedOut);

    Ok(())
}
