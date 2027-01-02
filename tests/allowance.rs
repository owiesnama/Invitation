use app::models::{Entitlement, EntitlementSource};
use app::models::{Invitation, InvitationStatus, User};
use app::support::share_card::ShareCard;
use app::testing::{at, dashboard};
use laravel::model::create;
use laravel::model::update;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::json;

async fn owner_of(invitation: &Invitation) -> laravel::Result<User> {
    Ok(User::find(invitation.user_id)
        .await?
        .expect("the invitation has an owner"))
}

/// A draft with details applied, so only its package and theme can keep it from being published.
async fn draft_with(package: Option<&'static str>) -> laravel::Result<Invitation> {
    let factory = Invitation::factory().state(|invitation, _| invitation.status(InvitationStatus::Draft));

    match package {
        Some(slug) => factory.with_package(slug).create().await,
        None => factory.create().await,
    }
}

/// Sends a change from the builder and checks the error the server gave at `field`, or that it gave none.
async fn answers(
    app: &Application,
    invitation: &Invitation,
    path: &str,
    form: &[(&str, &str)],
    field: &str,
    error: Option<&str>,
) -> laravel::Result<()> {
    let page = app
        .patch(dashboard(invitation, path))
        .acting_as(&owner_of(invitation).await?)
        .from(&dashboard(invitation, "/edit"))
        .form(form.to_vec())
        .follow_redirects()
        .await
        .assert_inertia();
    let key = format!("errors.{field}");
    match error {
        Some(error) => page.equals(&key, error),
        None => page.missing(&key),
    };

    Ok(())
}

#[laravel::test]
async fn before_a_package_everything_can_be_tried_but_not_published(app: Application) -> laravel::Result<()> {
    let invitation = draft_with(None).await?;
    let owner = owner_of(&invitation).await?;

    answers(&app, &invitation, "/theme", &[("theme", "emerald")], "theme", None).await?;
    answers(
        &app,
        &invitation,
        "/theme-settings",
        &[("palette", "plum")],
        "palette",
        None,
    )
    .await?;
    answers(&app, &invitation, "/music", &[("music", "hijaz")], "music", None).await?;

    app.get(dashboard(&invitation, "/preview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("look.palette", "plum")
        .equals("music", "hijaz");

    app.get(dashboard(&invitation, "/overview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("publishing_problems", json!(["package"]));
    app.get(dashboard(&invitation, "/package"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("package", json!(null))
        .equals("packages.0.slug", "basic")
        .equals("packages.2.slug", "premium");
    app.post(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/overview"))
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.publication", "package");

    Ok(())
}

#[laravel::test]
async fn a_package_refuses_what_it_does_not_include(app: Application) -> laravel::Result<()> {
    let invitation = draft_with(Some("basic")).await?;

    answers(
        &app,
        &invitation,
        "/theme",
        &[("theme", "emerald")],
        "theme",
        Some("package"),
    )
    .await?;
    answers(&app, &invitation, "/theme", &[("theme", "minimal")], "theme", None).await?;
    assert_eq!(Invitation::find_or_fail(invitation.id).await?.theme, "minimal");

    answers(
        &app,
        &invitation,
        "/theme-settings",
        &[("palette", "night")],
        "palette",
        Some("package"),
    )
    .await?;
    // Minimal has no fonts; Gold's first is its own.
    let mut gold = Invitation::find_or_fail(invitation.id).await?;
    update!(gold { theme: "gold" }).await?;
    answers(
        &app,
        &gold,
        "/theme-settings",
        &[("font", "naskh")],
        "font",
        Some("package"),
    )
    .await?;
    answers(&app, &gold, "/theme-settings", &[("font", "ruqaa")], "font", None).await?;
    update!(gold { theme: "minimal" }).await?;
    answers(
        &app,
        &invitation,
        "/music",
        &[("music", "hijaz")],
        "music",
        Some("package"),
    )
    .await?;
    // Going back is always possible.
    answers(
        &app,
        &invitation,
        "/theme-settings",
        &[("palette", "white")],
        "palette",
        None,
    )
    .await?;
    answers(&app, &invitation, "/music", &[("music", "none")], "music", None).await?;

    let premium = draft_with(Some("premium")).await?;
    answers(&app, &premium, "/theme", &[("theme", "emerald")], "theme", None).await?;
    answers(
        &app,
        &premium,
        "/theme-settings",
        &[("palette", "plum")],
        "palette",
        None,
    )
    .await?;
    answers(&app, &premium, "/music", &[("music", "hijaz")], "music", None).await?;

    Ok(())
}

#[laravel::test]
async fn what_a_package_excludes_is_not_shown_and_does_not_block_publishing(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    // Chosen while trying everything, before Basic was bought: a palette, and the default music.
    let mut invitation = draft_with(None).await?;
    let looks = r#"{"gold":{"palette":"night","font":"naskh"}}"#;
    update!(invitation {
        theme_settings: Some(looks.to_string())
    })
    .await?;
    app.command(&format!("package:grant {} basic --paid=5 --note=x", invitation.slug))
        .await
        .assert_successful();
    let owner = owner_of(&invitation).await?;

    app.get(dashboard(&invitation, "/overview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("publishing_problems", json!([]));
    app.get(dashboard(&invitation, "/package"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("package.slug", "basic")
        .equals("package.limits.looks", false);
    app.post(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .await
        .assert_redirect();

    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("look.palette", "classic")
        .equals("look.font", "ruqaa")
        .equals("music", "none");
    app.get(dashboard(&invitation, "/edit"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("look.palette", "classic")
        .equals("package.slug", "basic")
        .equals("music", "none");
    app.get(dashboard(&invitation, "/preview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("look.palette", "classic")
        .equals("music", "none");

    // The share card is drawn in the theme's own look too.
    let shown = Invitation::find_or_fail(invitation.id).await?;
    let card = ShareCard::of(
        shown.id,
        "gold",
        &shown.wedding(),
        &shown.look("gold", &shown.allowance().await?),
    )?;
    assert_eq!(
        shown.look("gold", &shown.allowance().await?).palette.as_deref(),
        Some("classic")
    );
    app.get(at(&invitation, "/og-card.jpg")).await.assert_ok();
    disk.assert_exists(&card.path()).await;

    // The choice is kept, for a package that includes it.
    let kept = Invitation::find_or_fail(invitation.id).await?;
    assert_eq!(kept.theme_settings.as_deref(), Some(looks));

    Ok(())
}

#[laravel::test]
async fn a_theme_outside_the_package_keeps_it_from_being_published(app: Application) -> laravel::Result<()> {
    let mut invitation = draft_with(None).await?;
    update!(invitation { theme: "emerald" }).await?;
    app.command(&format!("package:grant {} basic --paid=5 --note=x", invitation.slug))
        .await
        .assert_successful()
        .assert_error_output_contains("Its theme `emerald` isn't in Basic");
    let owner = owner_of(&invitation).await?;

    app.get(dashboard(&invitation, "/overview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("publishing_problems", json!(["theme"]));
    app.post(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/overview"))
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.publication", "theme");
    assert_eq!(
        Invitation::find_or_fail(invitation.id).await?.status,
        InvitationStatus::Draft
    );

    // An unknown theme falls back to `gold`, which every package includes.
    update!(invitation { theme: "retired-theme" }).await?;
    app.get(dashboard(&invitation, "/overview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("publishing_problems", json!([]));

    Ok(())
}

#[laravel::test]
async fn the_operator_changes_a_packages_end_only_with_force(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().with_package("basic").create().await?;
    let ends = Invitation::find_or_fail(invitation.id).await?.expires_at;
    assert!(ends.is_some());

    app.command(&format!("invitation:expire {} --never", invitation.slug))
        .await
        .assert_error_output_contains("has a package");
    assert_eq!(Invitation::find_or_fail(invitation.id).await?.expires_at, ends);

    app.command(&format!("invitation:expire {} --at=2030-01-01", invitation.slug))
        .await
        .assert_error_output_contains("has a package");
    assert_eq!(Invitation::find_or_fail(invitation.id).await?.expires_at, ends);

    app.command(&format!("invitation:expire {} --never --force", invitation.slug))
        .await
        .assert_successful();
    assert_eq!(Invitation::find_or_fail(invitation.id).await?.expires_at, None);

    Ok(())
}

#[laravel::test]
async fn a_complimentary_package_allows_everything_and_publishing(app: Application) -> laravel::Result<()> {
    let mut invitation = draft_with(None).await?;
    // As the migration gives the wedding the platform began with.
    create!(Entitlement {
        invitation_id: invitation.id,
        package_id: None::<u64>,
        snapshot: r#"{"slug":"complimentary","name_ar":"مجانية","name_en":"Complimentary","price":0,"limits":{"themes":null,"looks":true,"music":true,"wish_media":["photo","audio","video"],"wishes":null,"rsvps":null,"storage_megabytes":null,"days":null}}"#,
        paid: 0_u64,
        paid_currency: app::support::money::Unit::Usd,
        source: EntitlementSource::Complimentary,
        note: "The wedding the platform began with",
        started_at: laravel::now().timestamp(),
    })
    .await?;
    update!(invitation {
        theme: "emerald",
        music: Some("hijaz".to_string())
    })
    .await?;
    answers(
        &app,
        &invitation,
        "/theme-settings",
        &[("palette", "plum")],
        "palette",
        None,
    )
    .await?;
    let owner = owner_of(&invitation).await?;

    app.get(dashboard(&invitation, "/overview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("publishing_problems", json!([]));
    app.get(dashboard(&invitation, "/package"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("package.slug", "complimentary")
        .equals("package.ends_at", json!(null));
    app.post(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .await
        .assert_redirect();
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("theme", "emerald")
        .equals("look.palette", "plum")
        .equals("music", "hijaz");

    Ok(())
}
