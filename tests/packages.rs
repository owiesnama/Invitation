use app::models::{Entitlement, EntitlementSource, Invitation, Limits, MediaKind, Package, User};
use app::testing::dashboard;
use laravel::db;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, civil};

fn noon(year: i16, month: i8, day: i8) -> Timestamp {
    civil::date(year, month, day)
        .at(12, 0, 0, 0)
        .in_tz("UTC")
        .expect("UTC is a time zone")
        .timestamp()
}

async fn package(slug: &str) -> laravel::Result<Package> {
    Ok(Package::find_by_slug(slug).await?.expect("the package exists"))
}

#[laravel::test]
async fn the_packages_are_sold_in_order_priced_in_cents(_app: Application) -> laravel::Result<()> {
    let packages = Package::in_order().await?;
    let sold: Vec<_> = packages
        .iter()
        .map(|package| (package.slug.as_str(), package.price, package.available))
        .collect();
    assert_eq!(
        sold,
        [
            ("basic", 500, true),
            ("standard", 1_500, true),
            ("premium", 2_500, true)
        ]
    );

    let basic = &packages[0].limits;
    assert_eq!(basic.themes.as_ref().map(Vec::len), Some(8));
    assert!(
        basic
            .themes
            .as_ref()
            .is_some_and(|themes| themes.contains(&"gold".to_string()))
    );
    assert!(!basic.looks && !basic.music);
    assert_eq!(basic.wish_media, [MediaKind::Photo]);
    assert_eq!((basic.wishes, basic.days), (Some(150), Some(90)));

    let premium = &packages[2].limits;
    assert_eq!(premium.themes, None);
    assert_eq!(
        premium.wish_media,
        [MediaKind::Photo, MediaKind::Audio, MediaKind::Video]
    );
    assert_eq!((premium.wishes, premium.days), (None, Some(365)));

    // A fresh database has no wedding the platform began with, so nobody has a package.
    assert_eq!(Entitlement::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn granting_a_package_keeps_it_as_it_was_and_starts_the_period(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    app.travel_to(noon(2027, 1, 10));

    app.command(&format!(
        "package:grant {} basic --paid=5 --note='Paid by bank transfer'",
        invitation.slug
    ))
    .await
    .assert_successful()
    .assert_error_output_contains("has Basic until 2027-04-10");

    let granted = Entitlement::active_for(&invitation).await?.expect("it has a package");
    assert_eq!(granted.paid, 500);
    assert_eq!(granted.source, EntitlementSource::Manual);
    assert_eq!(granted.note, "Paid by bank transfer");
    assert_eq!(granted.started_at, noon(2027, 1, 10));
    assert_eq!(
        Invitation::find_or_fail(invitation.id).await?.expires_at,
        Some(noon(2027, 4, 10)),
        "90 days after activation"
    );

    // Editing the package changes nothing already sold.
    let mut basic = package("basic").await?;
    let limits = Limits {
        wishes: Some(10),
        ..basic.limits.clone()
    };
    update!(basic {
        price: 5_000_u64,
        limits
    })
    .await?;
    let kept = Entitlement::active_for(&invitation)
        .await?
        .expect("it still has it")
        .package();
    assert_eq!((kept.price, kept.limits.wishes), (500, Some(150)));

    app.command("package:list")
        .await
        .assert_successful()
        .assert_output_contains("basic")
        .assert_output_contains(&invitation.slug)
        .assert_output_contains("2027-04-10");

    Ok(())
}

#[laravel::test]
async fn a_package_with_no_end_leaves_the_invitation_without_one(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let mut premium = package("premium").await?;
    let limits = Limits {
        days: None,
        ..premium.limits.clone()
    };
    update!(premium { limits }).await?;

    app.command(&format!(
        "package:grant {} premium --paid=25 --note=Lifetime",
        invitation.slug
    ))
    .await
    .assert_successful()
    .assert_error_output_contains("with no end");
    assert_eq!(Invitation::find_or_fail(invitation.id).await?.expires_at, None);

    Ok(())
}

#[laravel::test]
async fn a_grant_needs_a_real_invitation_package_amount_and_note(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let slug = &invitation.slug;

    app.command("package:grant nobody-here basic --paid=5 --note=x")
        .await
        .assert_error_output_contains("no invitation");
    app.command(&format!("package:grant {slug} gold --paid=5 --note=x"))
        .await
        .assert_error_output_contains("no package");
    for amount in ["99.555", "-1", "abc", "99.", ".50"] {
        app.command(&format!("package:grant {slug} basic --paid={amount} --note=x"))
            .await
            .assert_error_output_contains("isn't an amount in US dollars");
    }
    app.command(&format!("package:grant {slug} basic --paid=5 --note=' '"))
        .await
        .assert_error_output_contains("--note");

    let mut basic = package("basic").await?;
    update!(basic { available: false }).await?;
    app.command(&format!("package:grant {slug} basic --paid=5 --note=x"))
        .await
        .assert_error_output_contains("no longer sold");

    assert_eq!(Entitlement::query().count().await?, 0);
    assert_eq!(Invitation::find_or_fail(invitation.id).await?.expires_at, None);

    Ok(())
}

#[laravel::test]
async fn a_payment_other_than_the_price_is_confirmed_first(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let question = "15 USD is due, but 10.50 USD was paid. Grant it anyway?";

    app.command(&format!(
        "package:grant {} standard --paid=10.50 --note=Discount",
        invitation.slug
    ))
    .expects_confirmation(question, false)
    .await
    .assert_successful();
    assert!(Entitlement::active_for(&invitation).await?.is_none());

    app.command(&format!(
        "package:grant {} standard --paid=10.50 --note=Discount",
        invitation.slug
    ))
    .expects_confirmation(question, true)
    .await
    .assert_successful();
    assert_eq!(
        Entitlement::active_for(&invitation).await?.map(|granted| granted.paid),
        Some(1_050)
    );

    let unasked = Invitation::factory().create().await?;
    app.command(&format!(
        "package:grant {} standard --paid=0 --note=Gift --force",
        unasked.slug
    ))
    .await
    .assert_successful();
    assert_eq!(
        Entitlement::active_for(&unasked).await?.map(|granted| granted.paid),
        Some(0)
    );

    Ok(())
}

#[laravel::test]
async fn the_same_package_twice_is_refused(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    app.command(&format!(
        "package:grant {} basic --paid=5 --note=First",
        invitation.slug
    ))
    .await
    .assert_successful();
    let ends = Invitation::find_or_fail(invitation.id).await?.expires_at;

    app.command(&format!(
        "package:grant {} basic --paid=5 --note=Second",
        invitation.slug
    ))
    .await
    .assert_error_output_contains("there are no downgrades");

    assert_eq!(Entitlement::query().count().await?, 1);
    assert_eq!(Invitation::find_or_fail(invitation.id).await?.expires_at, ends);

    Ok(())
}

#[laravel::test]
async fn the_database_refuses_a_second_active_package(_app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let mut copy = invitation.clone();
    Entitlement::grant(&mut copy, &package("basic").await?, 500, "First")
        .await?
        .expect("granted");

    let id = invitation.id;
    let second = db::query!(
        "INSERT INTO entitlements (invitation_id, snapshot, paid, source, note, started_at, created_at, updated_at)
         VALUES ({id}, '{{}}', 0, 'manual', 'racing', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .statement()
    .await;
    let refused = second.expect_err("the partial unique index refuses it");
    assert!(
        db::is_unique_violation(&refused),
        "which `grant` reads as already having one"
    );

    Ok(())
}

async fn on(day: civil::Date) -> laravel::Result<Invitation> {
    let mut invitation = Invitation::factory().create().await?;
    let mut wedding = app::support::wedding::placeholder();
    wedding.day = day;
    wedding.time_zone = "UTC".to_string();
    invitation.save_wedding(&wedding).await?;

    Ok(invitation)
}

#[laravel::test]
async fn the_operator_is_warned_when_a_package_ends_before_wishes_close(app: Application) -> laravel::Result<()> {
    app.travel_to(noon(2027, 1, 10));
    // Basic's 90 days end on 10 April; wishes stay open 30 days after the day.
    let soon = on(civil::date(2027, 3, 1)).await?;
    let late = on(civil::date(2027, 3, 20)).await?;

    app.command(&format!("package:grant {} basic --paid=5 --note=x", soon.slug))
        .await
        .assert_successful()
        .assert_error_output_missing("ends before the wedding day");
    app.command(&format!("package:grant {} basic --paid=5 --note=x", late.slug))
        .await
        .assert_successful()
        .assert_error_output_contains("ends before the wedding day");

    Ok(())
}

#[laravel::test]
async fn a_snapshot_reads_what_it_lacks_as_no_limit(_app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let older = create!(Entitlement {
        invitation_id: invitation.id,
        package_id: None::<u64>,
        snapshot: r#"{"slug":"basic","name_ar":"أساسية","name_en":"Basic","price":9900,"limits":{"looks":false}}"#,
        paid: 9_900_u64,
        paid_currency: app::support::money::Unit::Usd,
        source: EntitlementSource::Manual,
        note: "Sold before the other limits existed",
        started_at: laravel::now().timestamp(),
    })
    .await?;

    let limits = older.package().limits;
    assert!(!limits.looks, "what it says is kept");
    assert_eq!(limits.wishes, None);
    assert_eq!(limits.themes, None);
    assert!(limits.music);
    assert_eq!(
        limits.wish_media,
        [MediaKind::Photo, MediaKind::Audio, MediaKind::Video]
    );

    let mut unreadable = older;
    update!(unreadable { snapshot: "not json" }).await?;
    assert_eq!(
        unreadable.package().limits,
        Limits::default(),
        "a fault never closes an invitation"
    );

    Ok(())
}

#[laravel::test]
async fn a_copy_starts_without_the_originals_package(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let mut original = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    Entitlement::grant(&mut original, &package("standard").await?, 1_500, "x")
        .await?
        .expect("granted");

    app.post(dashboard(&original, "/copies"))
        .acting_as(&owner)
        .form([("slug", "the-copy")])
        .await
        .assert_redirect();

    let copy = Invitation::find_by_slug("the-copy").await?.expect("the copy is made");
    assert!(Entitlement::active_for(&copy).await?.is_none());
    assert_eq!(copy.expires_at, None);
    assert!(Entitlement::active_for(&original).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn deleting_an_invitation_takes_its_package_after_warning(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let mut invitation = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    let mut other = Invitation::factory().create().await?;

    app.get(dashboard(&invitation, "/settings"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("has_package", false);

    Entitlement::grant(&mut invitation, &package("basic").await?, 500, "x")
        .await?
        .expect("granted");
    Entitlement::grant(&mut other, &package("basic").await?, 500, "x")
        .await?
        .expect("granted");
    app.get(dashboard(&invitation, "/settings"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("has_package", true);

    app.delete(dashboard(&invitation, ""))
        .acting_as(&owner)
        .form([("slug", invitation.slug.as_str())])
        .await
        .assert_redirect();

    assert!(Invitation::find(invitation.id).await?.is_none());
    assert_eq!(
        Entitlement::query().count().await?,
        1,
        "only the other invitation's package is left"
    );
    assert!(Entitlement::active_for(&other).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn deleting_an_account_takes_its_packages_after_warning(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let mut invitation = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    let mut other = Invitation::factory().create().await?;

    app.get("/account")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("packages_owned", 0);

    Entitlement::grant(&mut invitation, &package("basic").await?, 500, "x")
        .await?
        .expect("granted");
    Entitlement::grant(&mut other, &package("basic").await?, 500, "x")
        .await?
        .expect("granted");
    app.get("/account")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("packages_owned", 1);

    // One given for free isn't refunded either, so the warning doesn't count it.
    let free = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    create!(Entitlement {
        invitation_id: free.id,
        package_id: None::<u64>,
        snapshot: "{}",
        paid: 0_u64,
        paid_currency: app::support::money::Unit::Usd,
        source: EntitlementSource::Complimentary,
        note: "A gift",
        started_at: laravel::now().timestamp(),
    })
    .await?;
    app.get("/account")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("packages_owned", 1);

    app.delete("/account")
        .acting_as(&owner)
        .form([("password", "password"), ("email", owner.email.as_str())])
        .await
        .assert_redirect_to("/");

    assert!(Invitation::find(invitation.id).await?.is_none());
    assert_eq!(Entitlement::query().count().await?, 1);
    assert!(Entitlement::active_for(&other).await?.is_some());

    Ok(())
}
