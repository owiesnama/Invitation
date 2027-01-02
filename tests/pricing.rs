use app::http::Lang;
use app::models::{Entitlement, EntitlementSource, Invitation, Package, User};
use app::support::money;
use app::testing::{at, dashboard};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

fn with_sign_up_closed() -> Application {
    app::testing::configure()
        .with_env("REGISTRATION_OPEN", "false")
        .create()
}

async fn customer_choosing(currency: &str) -> laravel::Result<User> {
    let mut customer = User::factory().create().await?;
    update!(customer {
        currency: Some(currency.to_string())
    })
    .await?;

    Ok(customer)
}

#[laravel::test]
async fn pricing_is_in_arabic_at_its_address_and_in_english_under_en(app: Application) {
    for (path, lang, dir, title, names, prices, start) in [
        (
            "/pricing",
            "ar",
            "rtl",
            "أسعار الباقات · مرحب",
            ["أساسية", "مميّزة", "فاخرة"],
            ["5 دولارات", "15 دولاراً", "25 دولاراً"],
            "/start?from=pricing",
        ),
        (
            "/en/pricing",
            "en",
            "ltr",
            "Pricing · Marhab",
            ["Basic", "Standard", "Premium"],
            ["$5", "$15", "$25"],
            "/start?from=pricing&lang=en",
        ),
    ] {
        let response = app.get(path).await;
        response
            .assert_ok()
            .assert_see(&format!(r#"<html lang="{lang}" dir="{dir}">"#))
            .assert_dont_see(r#"name="robots""#);
        let html = response.text();
        for alternate in [
            r#"rel="alternate" href="http://localhost:8000/pricing" hreflang="ar""#,
            r#"rel="alternate" href="http://localhost:8000/en/pricing" hreflang="en""#,
            r#"rel="alternate" href="http://localhost:8000/pricing" hreflang="x-default""#,
        ] {
            assert!(html.contains(alternate), "{path} names {alternate}\n\n{html}");
        }
        app.get(path)
            .await
            .assert_head()
            .title(title)
            .has("description")
            .link("canonical", &format!("http://localhost:8000{path}"));

        let page = response.assert_inertia();
        page.component("Marketing/Pricing")
            .equals("lang", lang)
            .equals("visitor", "guest")
            .equals("asks_to_join", false)
            .equals("start", start)
            .equals("address", path)
            .equals("other_language", if lang == "ar" { "/en/pricing" } else { "/pricing" })
            .equals("currency", Value::Null)
            .equals("gallery", if lang == "ar" { "/templates" } else { "/en/templates" })
            // Retention needs STORAGE_EXPIRE and a delivering mailer, which tests have neither of.
            .equals("retention", false)
            .has_count("packages", 3);
        for (index, (name, price)) in names.iter().zip(prices).enumerate() {
            page.equals(&format!("packages.{index}.name"), *name)
                .equals(&format!("packages.{index}.price"), price)
                .equals(&format!("packages.{index}.approximately"), Value::Null);
        }
        // The table's rows are the packages' own limits, from the `packages` table.
        page.equals("packages.0.slug", "basic")
            .equals("packages.0.limits.wishes", 150)
            .equals("packages.0.limits.rsvps", 150)
            .equals("packages.0.limits.storage_megabytes", 500)
            .equals("packages.0.limits.days", 90)
            .equals("packages.2.limits.wishes", Value::Null)
            .equals("packages.2.limits.wish_media", json!(["photo", "audio", "video"]));
    }
}

#[laravel::test]
async fn the_currencies_offered_are_those_with_a_recent_rate(app: Application) {
    // The riyal's and the Gulf's fixed rates, in the order prices are shown; none set by the operator yet.
    app.get("/en/pricing").await.assert_inertia().equals(
        "currencies",
        json!([
            { "code": "SAR", "ar": "ر.س" },
            { "code": "AED", "ar": "د.إ" },
            { "code": "QAR", "ar": "ر.ق" },
            { "code": "BHD", "ar": "د.ب" },
            { "code": "OMR", "ar": "ر.ع" },
        ]),
    );

    app.command("currency:rate EGP 49.70").await.assert_successful();
    app.get("/en/pricing")
        .await
        .assert_inertia()
        .has_count("currencies", 6)
        .equals("currencies.5.code", "EGP");
}

#[laravel::test]
async fn a_visitor_chooses_a_currency_shown_approximately(app: Application) {
    let page = app.get("/en/pricing?currency=QAR").await;
    page.assert_inertia()
        .equals("currency", "QAR")
        .equals("packages.0.price", "$5")
        .equals("packages.0.approximately", "(approx. 18 QAR)")
        .equals("packages.2.approximately", "(approx. 91 QAR)");
    // The canonical link leaves the query out.
    app.get("/en/pricing?currency=QAR")
        .await
        .assert_head()
        .link("canonical", "http://localhost:8000/en/pricing");

    app.get("/pricing?currency=qar")
        .await
        .assert_inertia()
        .equals("currency", "QAR")
        .equals("packages.0.price", "5 دولارات")
        .equals("packages.0.approximately", "(تقريباً 18 ر.ق)");

    // Worth more than 2 dollars: one decimal.
    app.get("/en/pricing?currency=BHD")
        .await
        .assert_inertia()
        .equals("packages.2.approximately", "(approx. 9.4 BHD)");
}

#[laravel::test]
async fn an_unknown_currency_shows_dollars_alone(app: Application) {
    for query in ["XYZ", "", "USD", "usd"] {
        app.get(format!("/en/pricing?currency={query}"))
            .await
            .assert_inertia()
            .equals("currency", Value::Null)
            .equals("packages.0.price", "$5")
            .equals("packages.0.approximately", Value::Null);
    }
}

#[laravel::test]
async fn an_operator_rate_is_shown_for_30_days_and_not_after(app: Application) {
    app.command("currency:rate EGP 49.70").await.assert_successful();
    app.get("/en/pricing?currency=EGP")
        .await
        .assert_inertia()
        .equals("currency", "EGP")
        .equals("packages.0.approximately", "(approx. 249 EGP)");

    app.travel(31.days());
    app.get("/en/pricing?currency=EGP")
        .await
        .assert_inertia()
        .equals("currency", Value::Null)
        .equals("packages.0.approximately", Value::Null)
        .has_count("currencies", 5);
}

#[laravel::test]
async fn a_signed_in_visitor_starts_with_their_accounts_currency(app: Application) -> laravel::Result<()> {
    app.command("currency:rate KWD 0.306").await.assert_successful();
    let kuwaiti = customer_choosing("KWD").await?;

    app.get("/en/pricing")
        .acting_as(&kuwaiti)
        .await
        .assert_inertia()
        .equals("visitor", "customer")
        .equals("currency", "KWD")
        .equals("packages.0.approximately", "(approx. 1.5 KWD)");
    // A choice in the address wins, dollars alone included.
    app.get("/en/pricing?currency=QAR")
        .acting_as(&kuwaiti)
        .await
        .assert_inertia()
        .equals("packages.0.approximately", "(approx. 18 QAR)");
    app.get("/en/pricing?currency=USD")
        .acting_as(&kuwaiti)
        .await
        .assert_inertia()
        .equals("currency", Value::Null)
        .equals("packages.0.approximately", Value::Null);

    // An account currency without a recent rate shows dollars alone.
    let egyptian = customer_choosing("EGP").await?;
    app.get("/pricing")
        .acting_as(&egyptian)
        .await
        .assert_inertia()
        .equals("currency", Value::Null)
        .equals("packages.0.approximately", Value::Null);

    Ok(())
}

/// The page and the invitation's Package tab show one price, in the same words.
#[laravel::test]
async fn prices_match_the_package_tab(app: Application) -> laravel::Result<()> {
    let qatari = customer_choosing("QAR").await?;
    let invitation = Invitation::factory().for_(Invitation::user, &qatari).create().await?;

    let tab = app.get(dashboard(&invitation, "/package")).acting_as(&qatari).await;
    let tab = tab.assert_inertia();
    let pricing = app.get("/pricing").acting_as(&qatari).await;
    let pricing = pricing.assert_inertia();
    let landing = app.get("/").acting_as(&qatari).await;
    let landing = landing.assert_inertia();

    for index in 0..3 {
        let shown = tab.prop(&format!("packages.{index}.price_shown")).cloned();
        for page in [&pricing, &landing] {
            let price = page
                .prop(&format!("packages.{index}.price"))
                .and_then(Value::as_str)
                .unwrap_or_default();
            let approximately = page
                .prop(&format!("packages.{index}.approximately"))
                .and_then(Value::as_str)
                .unwrap_or_default();
            assert_eq!(shown, Some(json!(format!("{price} {approximately}"))));
        }
        assert_eq!(
            tab.prop(&format!("packages.{index}.limits")),
            pricing.prop(&format!("packages.{index}.limits"))
        );
    }

    Ok(())
}

#[laravel::test]
async fn a_package_not_on_sale_is_not_listed(app: Application) -> laravel::Result<()> {
    let mut standard = Package::find_by_slug("standard").await?.expect("Standard is sold");
    update!(standard { available: false }).await?;

    for path in ["/en/pricing", "/en"] {
        app.get(path)
            .await
            .assert_inertia()
            .has_count("packages", 2)
            .equals("packages.0.slug", "basic")
            .equals("packages.1.slug", "premium");
    }

    Ok(())
}

#[laravel::test]
async fn with_no_package_on_sale_the_pages_list_none(app: Application) -> laravel::Result<()> {
    for mut package in Package::in_order().await? {
        update!(package { available: false }).await?;
    }

    for path in ["/pricing", "/en/pricing", "/"] {
        app.get(path)
            .await
            .assert_ok()
            .assert_inertia()
            .has_count("packages", 0);
    }

    Ok(())
}

#[laravel::test]
async fn the_landing_page_shows_the_packages_prices(app: Application) {
    for (path, pricing, price) in [("/", "/pricing", "5 دولارات"), ("/en", "/en/pricing", "$5")] {
        app.get(path)
            .await
            .assert_inertia()
            .equals("pricing", pricing)
            .has_count("packages", 3)
            .equals("packages.0.price", price)
            .equals("packages.0.approximately", Value::Null);
    }
}

#[laravel::test(app = with_sign_up_closed)]
async fn while_sign_up_is_closed_pricing_asks_to_join(app: Application) -> laravel::Result<()> {
    app.get("/en/pricing")
        .await
        .assert_inertia()
        .equals("asks_to_join", true)
        .equals("start", "/start?from=pricing&lang=en");
    app.get("/start?from=pricing&lang=en")
        .await
        .assert_redirect_to("/en#join");

    // Anyone signed in has an account.
    let customer = User::factory().create().await?;
    app.get("/pricing")
        .acting_as(&customer)
        .await
        .assert_inertia()
        .equals("asks_to_join", false)
        .equals("visitor", "customer");

    Ok(())
}

#[laravel::test]
async fn pricing_is_only_at_the_platforms_host(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;

    for path in ["/pricing", "/en/pricing"] {
        app.get(at(&invitation, path)).await.assert_not_found();
    }

    Ok(())
}

#[test]
fn prices_are_written_in_the_pages_language() {
    let qar = money::find("QAR").unwrap();
    let kwd = money::find("KWD").unwrap();

    assert_eq!(money::price(500, None, Lang::En), "$5");
    assert_eq!(money::price(550, None, Lang::En), "$5.50");
    assert_eq!(
        money::price(500, Some((qar, 3_640_000)), Lang::En),
        "$5 (approx. 18 QAR)"
    );
    assert_eq!(
        money::price(500, Some((kwd, 306_000)), Lang::En),
        "$5 (approx. 1.5 KWD)"
    );
    // Arabic, as the Package tab and `currency:rate` write it, is unchanged.
    assert_eq!(money::price(500, None, Lang::Ar), "5 دولارات");
    assert_eq!(money::price(550, None, Lang::Ar), "5.50 دولار");
    assert_eq!(
        money::price(500, Some((qar, 3_640_000)), Lang::Ar),
        "5 دولارات (تقريباً 18 ر.ق)"
    );
    assert_eq!(
        money::price(500, Some((kwd, 306_000)), Lang::Ar),
        "5 دولارات (تقريباً 1.5 د.ك)"
    );
}

fn with_whatsapp_alone() -> Application {
    app::testing::configure()
        .with_env("SUPPORT_WHATSAPP", "999123456789")
        .create()
}

fn with_both_contacts() -> Application {
    app::testing::configure()
        .with_envs([
            ("SUPPORT_WHATSAPP", "999123456789"),
            ("SUPPORT_EMAIL", "help@example.com"),
        ])
        .create()
}

#[laravel::test]
async fn the_page_names_only_the_ways_to_ask_the_package_tab_shows(app: Application) {
    app.get("/pricing")
        .await
        .assert_inertia()
        .equals("request_by", json!({ "whatsapp": false, "email": false }));
}

#[laravel::test(app = with_whatsapp_alone)]
async fn with_whatsapp_alone_the_page_names_whatsapp(app: Application) {
    app.get("/pricing")
        .await
        .assert_inertia()
        .equals("request_by", json!({ "whatsapp": true, "email": false }));
}

#[laravel::test(app = with_both_contacts)]
async fn with_both_contacts_the_page_names_both(app: Application) {
    app.get("/en/pricing")
        .await
        .assert_inertia()
        .equals("request_by", json!({ "whatsapp": true, "email": true }));
}

#[laravel::test]
async fn the_other_language_keeps_the_currency_shown(app: Application) -> laravel::Result<()> {
    for (path, other) in [
        ("/pricing?currency=QAR", "/en/pricing?currency=QAR"),
        ("/en/pricing?currency=qar", "/pricing?currency=QAR"),
        ("/en/pricing?currency=USD", "/pricing?currency=USD"),
        ("/en/pricing?currency=XYZ", "/pricing"),
        ("/en/pricing", "/pricing"),
    ] {
        app.get(path).await.assert_inertia().equals("other_language", other);
    }
    // An account's currency is kept too, so the other language doesn't fall back to it after dollars alone were chosen.
    let qatari = customer_choosing("QAR").await?;
    app.get("/pricing")
        .acting_as(&qatari)
        .await
        .assert_inertia()
        .equals("other_language", "/en/pricing?currency=QAR");

    Ok(())
}

#[laravel::test]
async fn the_landing_page_ignores_a_currency_in_its_address(app: Application) {
    app.get("/en?currency=QAR")
        .await
        .assert_inertia()
        .equals("packages.0.approximately", Value::Null);
}

#[laravel::test]
async fn a_package_counts_only_the_themes_that_exist(app: Application) -> laravel::Result<()> {
    app.get("/en/pricing")
        .await
        .assert_inertia()
        .equals("packages.0.themes_included", 8)
        .equals("packages.2.themes_included", app::support::themes::library().len())
        .equals("gallery", "/en/templates");

    let mut basic = Package::find_by_slug("basic").await?.expect("Basic is sold");
    let mut limits = basic.limits.clone();
    limits
        .themes
        .as_mut()
        .expect("Basic names its themes")
        .push("retired".to_string());
    update!(basic { limits }).await?;
    app.get("/pricing")
        .await
        .assert_inertia()
        .equals("packages.0.limits.themes.8", "retired")
        .equals("packages.0.themes_included", 8);

    Ok(())
}

#[laravel::test]
async fn the_package_tab_describes_a_complimentary_and_an_older_package(app: Application) -> laravel::Result<()> {
    for (snapshot, storage, themes) in [
        (
            r#"{"slug":"complimentary","name_ar":"مجانية","name_en":"Complimentary","price":0,"limits":{}}"#,
            Value::Null,
            app::support::themes::library().len(),
        ),
        // Sold before storage was counted: no limit, as it promised none.
        (
            r#"{"slug":"basic","name_ar":"أساسية","name_en":"Basic","price":9900,"limits":{"themes":["gold","minimal","gone"],"looks":false,"music":false,"wish_media":["photo"],"wishes":150,"days":90}}"#,
            Value::Null,
            2,
        ),
    ] {
        let owner = User::factory().create().await?;
        let invitation = Invitation::factory().for_(Invitation::user, &owner).create().await?;
        create!(Entitlement {
            invitation_id: invitation.id,
            package_id: None::<u64>,
            snapshot,
            paid: 0_u64,
            paid_currency: app::support::money::Unit::Usd,
            source: EntitlementSource::Complimentary,
            note: "A gift",
            started_at: laravel::now().timestamp(),
        })
        .await?;

        app.get(dashboard(&invitation, "/package"))
            .acting_as(&owner)
            .await
            .assert_inertia()
            .equals("package.limits.storage_megabytes", storage)
            .equals("package.limits.rsvps", Value::Null)
            .equals("package.themes_included", themes)
            .equals("packages.0.themes_included", 8);
    }

    Ok(())
}
