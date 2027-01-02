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

async fn theirs_of(owner: &User) -> laravel::Result<Invitation> {
    Ok(owner.invitations().first().await?.expect("the owner has an invitation"))
}

async fn assert_prices(app: &Application, owner: &User, invitation: &Invitation, basic: &str, premium: &str) {
    app.get(dashboard(invitation, "/package"))
        .acting_as(owner)
        .await
        .assert_inertia()
        .equals("packages.0.price_shown", basic)
        .equals("packages.2.price_shown", premium);
}

#[laravel::test]
async fn prices_are_in_dollars_and_approximately_in_the_accounts_currency(app: Application) -> laravel::Result<()> {
    let (dollars_alone, theirs) = owner_choosing(None).await?;
    assert_prices(&app, &dollars_alone, &theirs, "5 دولارات", "25 دولاراً").await;

    // Pegged to the dollar: 3.64 riyals each.
    let (qatari, theirs) = owner_choosing(Some("QAR")).await?;
    assert_prices(
        &app,
        &qatari,
        &theirs,
        "5 دولارات (تقريباً 18 ر.ق)",
        "25 دولاراً (تقريباً 91 ر.ق)",
    )
    .await;

    // Worth more than 2 dollars, so shown to one decimal.
    let (bahraini, theirs) = owner_choosing(Some("BHD")).await?;
    assert_prices(
        &app,
        &bahraini,
        &theirs,
        "5 دولارات (تقريباً 1.9 د.ب)",
        "25 دولاراً (تقريباً 9.4 د.ب)",
    )
    .await;

    // Set by the operator; shown only while recent.
    let (egyptian, theirs) = owner_choosing(Some("EGP")).await?;
    assert_prices(&app, &egyptian, &theirs, "5 دولارات", "25 دولاراً").await;
    app.command("currency:rate egp 49.70").await.assert_successful();
    assert_prices(
        &app,
        &egyptian,
        &theirs,
        "5 دولارات (تقريباً 249 ج.م)",
        "25 دولاراً (تقريباً 1243 ج.م)",
    )
    .await;

    for (currency, basic, premium) in [
        ("AED", "5 دولارات (تقريباً 18 د.إ)", "25 دولاراً (تقريباً 92 د.إ)"),
        ("OMR", "5 دولارات (تقريباً 1.9 ر.ع)", "25 دولاراً (تقريباً 9.6 ر.ع)"),
    ] {
        let (owner, theirs) = owner_choosing(Some(currency)).await?;
        assert_prices(&app, &owner, &theirs, basic, premium).await;
    }
    app.command("currency:rate KWD 0.306")
        .await
        .assert_error_output_contains("1 USD buys 0.306 KWD from now: 5 USD shows as 5 دولارات (تقريباً 1.5 د.ك).");
    let (kuwaiti, theirs) = owner_choosing(Some("KWD")).await?;
    assert_prices(
        &app,
        &kuwaiti,
        &theirs,
        "5 دولارات (تقريباً 1.5 د.ك)",
        "25 دولاراً (تقريباً 7.7 د.ك)",
    )
    .await;

    // Shown for 30 days after it was set, and not a moment after.
    app.travel((30 * 24 * 60 - 1).minutes());
    assert_prices(
        &app,
        &egyptian,
        &theirs_of(&egyptian).await?,
        "5 دولارات (تقريباً 249 ج.م)",
        "25 دولاراً (تقريباً 1243 ج.م)",
    )
    .await;
    app.travel(2.minutes());
    assert_prices(&app, &egyptian, &theirs_of(&egyptian).await?, "5 دولارات", "25 دولاراً").await;
    // ...while a fixed rate never goes stale.
    let (qatari, theirs) = owner_choosing(Some("QAR")).await?;
    assert_prices(
        &app,
        &qatari,
        &theirs,
        "5 دولارات (تقريباً 18 ر.ق)",
        "25 دولاراً (تقريباً 91 ر.ق)",
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn the_operator_sets_rates_for_the_currencies_shown(app: Application) -> laravel::Result<()> {
    app.command("currency:rate KWD 0.306").await.assert_successful();
    let kuwaiti = ExchangeRate::find_by_currency("KWD").await?.expect("the rate is set");
    assert_eq!((kuwaiti.rate, kuwaiti.fixed), (306_000, false));
    app.command("currency:rate KWD 0.31").await.assert_successful();
    assert_eq!(ExchangeRate::current("KWD").await?, Some(310_000));

    app.command("currency:rate USD 1")
        .await
        .assert_error_output_contains("aren't shown in `USD`");
    for refused in [
        "0",
        "abc",
        "1.1234567",
        "0.000000",
        "1e3",
        "1.",
        ".5",
        "١٣",
        "9999999999999",
    ] {
        app.command(&format!("currency:rate EGP {refused}"))
            .await
            .assert_error_output_contains("isn't a rate");
    }
    assert!(ExchangeRate::find_by_currency("EGP").await?.is_none());

    app.command("currency:rate QAR 1")
        .await
        .assert_error_output_contains("fixed to the US dollar");
    assert_eq!(ExchangeRate::current("QAR").await?, Some(3_640_000));
    app.command("currency:rate QAR 3.65 --force").await.assert_successful();
    let qatari = ExchangeRate::find_by_currency("QAR").await?.expect("it stays");
    assert_eq!((qatari.rate, qatari.fixed), (3_650_000, true));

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
        .equals("currencies.0.code", "SAR")
        .equals("currencies.11.code", "MAD");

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
