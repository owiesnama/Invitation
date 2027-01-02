use app::models::{
    Entitlement, EntitlementEnd, EntitlementSource, Invitation, InvitationStatus, Limits, Package, User,
};
use app::testing::dashboard;
use laravel::model::update;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan, civil};
use serde_json::json;

fn with_its_own_domain() -> Application {
    app::testing::configure()
        .with_env("INVITATION_DOMAINS", "owies-israa.test=owies-israa")
        .create()
}

fn noon(year: i16, month: i8, day: i8) -> Timestamp {
    civil::date(year, month, day)
        .at(12, 0, 0, 0)
        .in_tz("UTC")
        .expect("UTC is a time zone")
        .timestamp()
}

async fn reload(invitation: &Invitation) -> laravel::Result<Invitation> {
    Invitation::find_or_fail(invitation.id).await
}

async fn entitlements_of(invitation: &Invitation) -> laravel::Result<Vec<Entitlement>> {
    Entitlement::query()
        .filter(Entitlement::invitation_id.eq(invitation.id))
        .order_by(Entitlement::id.asc())
        .get()
        .await
}

fn grant(slug: &str, package: &str, paid: &str) -> String {
    format!("package:grant {slug} {package} --paid={paid} --note=x")
}

#[laravel::test]
async fn an_upgrade_charges_the_difference_and_keeps_the_first_start(app: Application) -> laravel::Result<()> {
    app.travel_to(noon(2027, 1, 10));
    let invitation = Invitation::factory().create().await?;
    app.command(&grant(&invitation.slug, "basic", "5"))
        .await
        .assert_successful();

    app.travel_to(noon(2027, 2, 1));
    app.command(&grant(&invitation.slug, "standard", "15"))
        .expects_confirmation("10 USD is due, but 15 USD was paid. Grant it anyway?", false)
        .await
        .assert_successful();
    assert_eq!(entitlements_of(&invitation).await?.len(), 1, "nothing changed");

    app.command(&grant(&invitation.slug, "standard", "10"))
        .await
        .assert_successful()
        .assert_error_output_contains("An upgrade to Standard: 10 USD is due");
    // Standard's 180 days, from the first start.
    assert_eq!(reload(&invitation).await?.expires_at, Some(noon(2027, 7, 9)));

    app.command(&grant(&invitation.slug, "premium", "10"))
        .await
        .assert_successful();
    assert_eq!(reload(&invitation).await?.expires_at, Some(noon(2028, 1, 10)));

    let chain = entitlements_of(&invitation).await?;
    let summary: Vec<_> = chain
        .iter()
        .map(|entitlement| {
            (
                entitlement.package().slug,
                entitlement.paid,
                entitlement.end_reason,
                entitlement.started_at,
            )
        })
        .collect();
    assert_eq!(
        summary,
        [
            (
                "basic".to_string(),
                500,
                Some(EntitlementEnd::Upgraded),
                noon(2027, 1, 10)
            ),
            (
                "standard".to_string(),
                1_000,
                Some(EntitlementEnd::Upgraded),
                noon(2027, 1, 10)
            ),
            ("premium".to_string(), 1_000, None, noon(2027, 1, 10)),
        ]
    );
    assert!(chain[0].ended_at.is_some() && chain[1].ended_at.is_some());

    Ok(())
}

#[laravel::test]
async fn there_are_no_downgrades(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().with_package("standard").create().await?;

    for package in ["basic", "standard"] {
        app.command(&grant(&invitation.slug, package, "0"))
            .await
            .assert_error_output_contains("there are no downgrades");
    }
    assert_eq!(entitlements_of(&invitation).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn an_upgrade_from_a_package_with_no_end_has_none(app: Application) -> laravel::Result<()> {
    let mut basic = Package::find_by_slug("basic").await?.expect("the package exists");
    let limits = Limits {
        days: None,
        ..basic.limits.clone()
    };
    update!(basic { limits }).await?;
    let invitation = Invitation::factory().with_package("basic").create().await?;
    assert_eq!(reload(&invitation).await?.expires_at, None);

    app.command(&grant(&invitation.slug, "standard", "10"))
        .await
        .assert_successful();
    assert_eq!(reload(&invitation).await?.expires_at, None);

    Ok(())
}

#[laravel::test]
async fn a_complimentary_package_is_ended_before_another(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    laravel::db::query!(
        "INSERT INTO entitlements (invitation_id, snapshot, paid, source, note, started_at, created_at, updated_at)
         SELECT id, '{{}}', 0, 'complimentary', 'x', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP
         FROM invitations"
    )
    .statement()
    .await?;

    app.command(&grant(&invitation.slug, "premium", "25"))
        .await
        .assert_error_output_contains("has a complimentary package");
    assert_eq!(entitlements_of(&invitation).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn buying_again_after_a_lapse_starts_anew_at_full_price(app: Application) -> laravel::Result<()> {
    app.travel_to(noon(2027, 1, 10));
    let invitation = Invitation::factory().with_package("premium").create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    app.travel_to(noon(2028, 2, 1));
    assert_eq!(reload(&invitation).await?.state(), "expired");

    // Cheaper than before is fine: it is a new purchase, not a downgrade.
    app.command(&grant(&invitation.slug, "basic", "5"))
        .await
        .assert_successful()
        .assert_error_output_contains("has lapsed");

    let invitation = reload(&invitation).await?;
    assert_eq!(invitation.status, InvitationStatus::Unpublished);
    assert_eq!(invitation.expires_at, Some(noon(2028, 5, 1)));
    let ends: Vec<_> = entitlements_of(&invitation)
        .await?
        .iter()
        .map(|entitlement| entitlement.end_reason)
        .collect();
    assert_eq!(ends, [Some(EntitlementEnd::Lapsed), None]);

    app.post(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .await
        .assert_redirect();
    assert_eq!(reload(&invitation).await?.status, InvitationStatus::Published);

    Ok(())
}

#[laravel::test]
async fn after_a_lapse_the_new_package_decides_the_theme(app: Application) -> laravel::Result<()> {
    app.travel_to(noon(2027, 1, 10));
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.theme("emerald"))
        .with_package("premium")
        .create()
        .await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    app.travel_to(noon(2028, 2, 1));

    app.command(&grant(&invitation.slug, "basic", "5"))
        .await
        .assert_successful();

    assert_eq!(reload(&invitation).await?.status, InvitationStatus::Unpublished);
    app.get(dashboard(&invitation, "/overview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("publishing_problems", json!(["theme"]));

    Ok(())
}

#[laravel::test]
async fn a_refund_unpublishes_and_deletes_nothing(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().with_package("basic").create().await?;
    app::models::Wish::factory()
        .for_(app::models::Wish::invitation, &invitation)
        .create()
        .await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let command = format!(
        "package:end {} --reason=refunded --note='Within 7 days'",
        invitation.slug
    );
    let question = format!(
        "End `{}`'s Basic, paid 5 USD on {}? It will be unpublished.",
        invitation.slug,
        laravel::now().strftime("%Y-%m-%d")
    );

    app.command(&command)
        .expects_confirmation(&question, false)
        .await
        .assert_successful();
    assert!(Entitlement::active_for(&invitation).await?.is_some(), "nothing changed");

    app.command(&command)
        .expects_confirmation(&question, true)
        .await
        .assert_successful();
    let invitation = reload(&invitation).await?;
    assert_eq!(invitation.status, InvitationStatus::Unpublished);
    assert_eq!(invitation.expires_at, None);
    assert_eq!(invitation.wishes().count().await?, 1);
    let ended = entitlements_of(&invitation).await?;
    assert_eq!(ended[0].end_reason, Some(EntitlementEnd::Refunded));

    app.get(dashboard(&invitation, "/package"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("package", json!(null));
    app.get(dashboard(&invitation, "/overview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("publishing_problems", json!(["package"]));
    app.command(&command)
        .await
        .assert_error_output_contains("no package to end");

    // Bought again, it can be published again.
    app.command(&grant(&invitation.slug, "basic", "5"))
        .await
        .assert_successful();
    app.post(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .await
        .assert_redirect();
    assert_eq!(reload(&invitation).await?.status, InvitationStatus::Published);

    Ok(())
}

#[laravel::test]
async fn a_cancelled_drafts_package_leaves_it_a_draft(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.status(InvitationStatus::Draft))
        .with_package("basic")
        .create()
        .await?;

    app.command(&format!(
        "package:end {} --reason=cancelled --note=Abuse --force",
        invitation.slug
    ))
    .await
    .assert_successful();
    assert_eq!(reload(&invitation).await?.status, InvitationStatus::Draft);
    assert_eq!(
        entitlements_of(&invitation).await?[0].end_reason,
        Some(EntitlementEnd::Cancelled)
    );

    app.command(&format!("package:end {} --reason=lapsed --note=x", invitation.slug))
        .await
        .assert_error_output_contains("--reason=refunded or --reason=cancelled");
    app.command(&format!("package:end {} --reason=refunded --note=' '", invitation.slug))
        .await
        .assert_error_output_contains("--note");
    app.command("package:end nobody-here --reason=refunded --note=x")
        .await
        .assert_error_output_contains("no invitation");

    Ok(())
}

#[laravel::test(app = with_its_own_domain)]
async fn a_kept_invitations_package_is_ended_only_with_force(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.slug("owies-israa"))
        .with_package("premium")
        .create()
        .await?;

    app.command("package:end owies-israa --reason=cancelled --note=x")
        .await
        .assert_error_output_contains("Pass --force");
    assert!(Entitlement::active_for(&invitation).await?.is_some());

    app.command("package:end owies-israa --reason=cancelled --note=x --force")
        .await
        .assert_successful();
    assert!(Entitlement::active_for(&invitation).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn the_dashboard_says_how_to_come_back_after_a_lapse(app: Application) -> laravel::Result<()> {
    app.travel_to(noon(2027, 1, 10));
    let invitation = Invitation::factory().with_package("basic").create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    app.travel(91.days());

    app.get(dashboard(&invitation, "/package"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("invitation.state", "expired")
        .equals("package.slug", "basic")
        .equals("package.ends_at", json!(noon(2027, 4, 10)));

    Ok(())
}

#[laravel::test]
async fn an_upgrade_never_brings_the_end_earlier(app: Application) -> laravel::Result<()> {
    app.travel_to(noon(2027, 1, 10));
    let invitation = Invitation::factory().with_package("basic").create().await?;
    app.command(&format!(
        "invitation:expire {} --at=2027-08-31 --force",
        invitation.slug
    ))
    .await
    .assert_successful();
    let extended = reload(&invitation).await?.expires_at;

    // Standard's 180 days from the first start would end on 9 July, already past.
    app.travel_to(noon(2027, 8, 1));
    app.command(&grant(&invitation.slug, "standard", "10"))
        .await
        .assert_successful();
    let upgraded = reload(&invitation).await?;
    assert_eq!(upgraded.expires_at, extended);
    assert_eq!(upgraded.state(), "published");

    app.command(&format!("invitation:expire {} --never --force", invitation.slug))
        .await
        .assert_successful();
    app.command(&grant(&invitation.slug, "premium", "10"))
        .await
        .assert_successful();
    assert_eq!(reload(&invitation).await?.expires_at, None);

    Ok(())
}

#[laravel::test]
async fn the_same_package_can_be_bought_again_after_a_lapse_and_a_draft_stays_a_draft(
    app: Application,
) -> laravel::Result<()> {
    app.travel_to(noon(2027, 1, 10));
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.status(InvitationStatus::Draft))
        .with_package("basic")
        .create()
        .await?;
    app.travel_to(noon(2027, 5, 1));

    app.command(&grant(&invitation.slug, "basic", "5"))
        .await
        .assert_successful();

    let invitation = reload(&invitation).await?;
    assert_eq!(invitation.status, InvitationStatus::Draft);
    assert_eq!(invitation.expires_at, Some(noon(2027, 7, 30)));
    let ends: Vec<_> = entitlements_of(&invitation)
        .await?
        .iter()
        .map(|entitlement| entitlement.end_reason)
        .collect();
    assert_eq!(ends, [Some(EntitlementEnd::Lapsed), None]);

    Ok(())
}

#[laravel::test(app = with_its_own_domain)]
async fn a_kept_invitation_is_bought_again_after_a_lapse_only_with_force(app: Application) -> laravel::Result<()> {
    app.travel_to(noon(2027, 1, 10));
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.slug("owies-israa"))
        .with_package("basic")
        .create()
        .await?;
    app.travel_to(noon(2027, 5, 1));

    app.command(&grant("owies-israa", "basic", "5"))
        .await
        .assert_error_output_contains("Pass --force");
    assert_eq!(entitlements_of(&invitation).await?.len(), 1);

    app.command(&format!("{} --force", grant("owies-israa", "basic", "5")))
        .await
        .assert_successful();
    assert_eq!(entitlements_of(&invitation).await?.len(), 2);

    Ok(())
}

#[laravel::test]
async fn a_grant_refuses_when_what_is_due_changed_after_it_was_confirmed(app: Application) -> laravel::Result<()> {
    app.travel_to(noon(2027, 1, 10));
    let invitation = Invitation::factory().with_package("basic").create().await?;
    let mut invitation = reload(&invitation).await?;
    let standard = Package::find_by_slug("standard").await?.expect("the package exists");
    let confirmed = Entitlement::quote(&invitation, &standard.snapshot())
        .await?
        .expect("an upgrade");

    // The period ends while the operator is confirming.
    app.travel_to(noon(2027, 5, 1));
    let granted = Entitlement::grant_as_quoted(
        &mut invitation,
        standard.id,
        &standard.snapshot(),
        1_000,
        EntitlementSource::Manual,
        "x",
        &confirmed,
    )
    .await?;

    assert_eq!(granted.err(), Some(app::models::GrantRefused::Changed));
    let ends: Vec<_> = entitlements_of(&invitation)
        .await?
        .iter()
        .map(|entitlement| entitlement.end_reason)
        .collect();
    assert_eq!(ends, [None], "the old one is still active");

    Ok(())
}

/// A package granted while prices were in SAR keeps its halalas, and counts at the riyal's peg when a dollar-priced
/// package is quoted against it.
#[laravel::test]
async fn a_package_granted_in_sar_is_quoted_against_at_the_peg(_app: Application) -> laravel::Result<()> {
    use app::support::money::Unit;

    let grant_in_sar = async |halalas: u64| -> laravel::Result<Invitation> {
        let invitation = Invitation::factory().create().await?;
        let (id, snapshot) = (
            invitation.id,
            // As stored before snapshots named a currency.
            format!(
                r#"{{"slug":"basic","name_ar":"أساسية","name_en":"Basic","price":{halalas},"limits":{{"days":90}}}}"#
            ),
        );
        laravel::db::query!(
            "INSERT INTO entitlements (invitation_id, snapshot, paid, source, note, started_at, created_at, updated_at)
             VALUES ({id}, {snapshot}, {halalas}, 'manual', 'x', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
        )
        .statement()
        .await?;

        Ok(invitation)
    };
    let standard = Package::find_by_slug("standard").await?.expect("sold").snapshot();

    // 30 SAR is 8 USD, so Standard's 15 USD is 7 more.
    let cheaper = grant_in_sar(3_000).await?;
    let active = Entitlement::active_for(&cheaper).await?.expect("active");
    assert_eq!((active.paid, active.paid_currency), (3_000, Unit::Sar));
    assert_eq!((active.package().currency, active.package().cents()), (Unit::Sar, 800));
    let quote = Entitlement::quote(&cheaper, &standard).await?.expect("an upgrade");
    assert_eq!(quote.due, 700);

    // Basic at 99 SAR cost 26.40 USD, more than Standard does now, so it isn't an upgrade.
    let dearer = grant_in_sar(9_900).await?;
    assert!(Entitlement::quote(&dearer, &standard).await?.is_err());

    Ok(())
}
