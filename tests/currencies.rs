use app::models::{ExchangeRate, Invitation, User};
use app::testing::dashboard;
use laravel::model::update;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::json;

async fn owner_choosing(currency: Option<&str>) -> laravel::Result<(User, Invitation)> {
    let mut owner = User::factory().create().await?;
    update!(owner {
        currency: currency.map(str::to_string)
    })
    .await?;
    let invitation = Invitation::factory().for_(Invitation::user, &owner).create().await?;

    Ok((owner, invitation))
}

async fn assert_prices(app: &Application, owner: &User, invitation: &Invitation, basic: &str, premium: &str) {
    app.get(dashboard(invitation, ""))
        .acting_as(owner)
        .await
        .assert_inertia()
        .equals("packages.0.price_shown", basic)
        .equals("packages.2.price_shown", premium);
}

#[laravel::test]
async fn prices_are_in_sar_and_approximately_in_the_accounts_currency(app: Application) -> laravel::Result<()> {
    let (sar_alone, theirs) = owner_choosing(None).await?;
    assert_prices(&app, &sar_alone, &theirs, "99 ر.س", "349 ر.س").await;

    // Pegged to the dollar as SAR is: 0.970667 a riyal.
    let (qatari, theirs) = owner_choosing(Some("QAR")).await?;
    assert_prices(
        &app,
        &qatari,
        &theirs,
        "99 ر.س (تقريباً 96 ر.ق)",
        "349 ر.س (تقريباً 339 ر.ق)",
    )
    .await;

    // Worth more than 10 SAR, so shown to one decimal.
    let (bahraini, theirs) = owner_choosing(Some("BHD")).await?;
    assert_prices(
        &app,
        &bahraini,
        &theirs,
        "99 ر.س (تقريباً 9.9 د.ب)",
        "349 ر.س (تقريباً 35.0 د.ب)",
    )
    .await;

    // Set by the operator; shown only while recent.
    let (egyptian, theirs) = owner_choosing(Some("EGP")).await?;
    assert_prices(&app, &egyptian, &theirs, "99 ر.س", "349 ر.س").await;
    app.command("currency:rate egp 13.25").await.assert_successful();
    assert_prices(
        &app,
        &egyptian,
        &theirs,
        "99 ر.س (تقريباً 1312 ج.م)",
        "349 ر.س (تقريباً 4624 ج.م)",
    )
    .await;

    app.travel(31.days());
    assert_prices(&app, &egyptian, &theirs, "99 ر.س", "349 ر.س").await;
    // ...while a fixed rate never goes stale.
    let (qatari, theirs) = owner_choosing(Some("QAR")).await?;
    assert_prices(
        &app,
        &qatari,
        &theirs,
        "99 ر.س (تقريباً 96 ر.ق)",
        "349 ر.س (تقريباً 339 ر.ق)",
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn the_operator_sets_rates_for_the_currencies_shown(app: Application) -> laravel::Result<()> {
    app.command("currency:rate KWD 0.0816").await.assert_successful();
    let kuwaiti = ExchangeRate::find_by_currency("KWD").await?.expect("the rate is set");
    assert_eq!((kuwaiti.rate, kuwaiti.fixed), (81_600, false));
    app.command("currency:rate KWD 0.082").await.assert_successful();
    assert_eq!(ExchangeRate::current("KWD").await?, Some(82_000));

    app.command("currency:rate USD 3.75")
        .await
        .assert_error_output_contains("aren't shown in `USD`");
    for refused in ["0", "abc", "1.1234567", "0.000000", "1e3"] {
        app.command(&format!("currency:rate EGP {refused}"))
            .await
            .assert_error_output_contains("isn't a rate");
    }
    assert!(ExchangeRate::find_by_currency("EGP").await?.is_none());

    app.command("currency:rate QAR 1")
        .await
        .assert_error_output_contains("fixed to the US dollar");
    assert_eq!(ExchangeRate::current("QAR").await?, Some(970_667));
    app.command("currency:rate QAR 0.97 --force").await.assert_successful();
    let qatari = ExchangeRate::find_by_currency("QAR").await?.expect("it stays");
    assert_eq!((qatari.rate, qatari.fixed), (970_000, true));

    Ok(())
}

#[laravel::test]
async fn an_account_chooses_the_currency_it_sees(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/account")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("currency", json!(null))
        .equals("currencies.0.code", "AED")
        .equals("currencies.10.code", "MAD");

    app.patch("/account/currency")
        .acting_as(&user)
        .from("/account")
        .form([("currency", "egp")])
        .await
        .assert_redirect_back_without_errors();
    assert_eq!(User::find_or_fail(user.id).await?.currency.as_deref(), Some("EGP"));

    app.patch("/account/currency")
        .acting_as(&user)
        .from("/account")
        .form([("currency", "USD")])
        .await
        .assert_redirect_back_with_errors(&["currency"]);
    assert_eq!(User::find_or_fail(user.id).await?.currency.as_deref(), Some("EGP"));

    let user = User::find_or_fail(user.id).await?;
    app.patch("/account/currency")
        .acting_as(&user)
        .from("/account")
        .form([("currency", "")])
        .await
        .assert_redirect_back_without_errors();
    assert_eq!(User::find_or_fail(user.id).await?.currency, None);

    app.patch("/account/currency")
        .form([("currency", "EGP")])
        .await
        .assert_redirect_to("/login");

    Ok(())
}
