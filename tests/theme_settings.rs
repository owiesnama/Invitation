use app::models::{Invitation, User};
use app::support::share_card::ShareCard;
use app::support::themes::{self, Choice, Settings};
use app::testing::{at, dashboard, update_for_guests};
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_owner_picks_a_palette_and_fonts_their_guests_see(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let classic = ShareCard::of(
        invitation.id,
        "gold",
        &invitation.wedding(),
        &invitation.look("gold", &invitation.allowance().await?),
    )?;

    app.get(dashboard(&invitation, "/edit"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("look.palette", "classic")
        .equals("look.font", "ruqaa")
        .equals("look.tokens", json!({}));

    app.patch(dashboard(&invitation, "/theme-settings"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/edit"))
        .form([("palette", "night"), ("font", "naskh")])
        .await
        .assert_redirect_back_without_errors();
    update_for_guests(&app, &invitation).await?;

    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("look.palette", "night")
        .equals("look.font", "naskh")
        .equals("look.tokens.color-scheme", "dark")
        .equals("look.tokens.--color-paper", "#17130e")
        .equals("look.tokens.--font-display-ar", "'Amiri', serif");

    // Sending one of the two keeps the other.
    app.patch(dashboard(&invitation, "/theme-settings"))
        .acting_as(&owner)
        .form([("palette", "rose")])
        .await
        .assert_redirect();
    update_for_guests(&app, &invitation).await?;
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("look.palette", "rose")
        .equals("look.font", "naskh");
    app.patch(dashboard(&invitation, "/theme-settings"))
        .acting_as(&owner)
        .form([("palette", "night")])
        .await
        .assert_redirect();
    update_for_guests(&app, &invitation).await?;

    // The share card follows the palette, and the one it replaces is cleared away.
    let invitation = Invitation::find_or_fail(invitation.id).await?;
    let night = ShareCard::of(
        invitation.id,
        "gold",
        &invitation.wedding(),
        &invitation.look("gold", &invitation.allowance().await?),
    )?;
    assert_ne!(night.version, classic.version);
    disk.assert_exists(&night.path()).await;
    app.get(at(&invitation, "/"))
        .await
        .assert_see(&format!("og-card.jpg?v={}", night.version));

    Ok(())
}

#[laravel::test]
async fn only_what_the_active_theme_offers_is_taken(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    // Sapphire is Emerald's, not Gold's.
    for (field, key) in [("palette", "sapphire"), ("font", "kufi"), ("palette", "")] {
        let answer = app
            .patch(dashboard(&invitation, "/theme-settings"))
            .acting_as(&owner)
            .from(&dashboard(&invitation, "/edit"))
            .form([(field, key)])
            .await;
        if key.is_empty() {
            answer.assert_redirect_back_without_errors();
        } else {
            answer.assert_redirect_back_with_errors(&[field]);
        }
    }

    // Bold has palettes but no font pairs.
    app.patch(dashboard(&invitation, "/theme"))
        .acting_as(&owner)
        .form([("theme", "bold")])
        .await
        .assert_redirect();
    app.patch(dashboard(&invitation, "/theme-settings"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/edit"))
        .form([("palette", "cobalt"), ("font", "naskh")])
        .await
        .assert_redirect_back_with_errors(&["font"]);

    Ok(())
}

#[laravel::test]
async fn each_theme_keeps_its_own_settings(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let choose = |theme: &'static str| {
        app.patch(dashboard(&invitation, "/theme"))
            .acting_as(&owner)
            .form([("theme", theme)])
    };

    app.patch(dashboard(&invitation, "/theme-settings"))
        .acting_as(&owner)
        .form([("palette", "night")])
        .await
        .assert_redirect();

    // Minimal has a palette called `night` too, but the owner never picked it there.
    choose("minimal").await.assert_redirect();
    update_for_guests(&app, &invitation).await?;
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("theme", "minimal")
        .equals("look.palette", "white")
        .equals("look.tokens", json!({}));

    choose("gold").await.assert_redirect();
    update_for_guests(&app, &invitation).await?;
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("look.palette", "night");

    Ok(())
}

#[laravel::test]
async fn a_palette_the_theme_no_longer_offers_reads_as_its_default(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let settings = r#"{"gold":{"palette":"retired","font":null}}"#;
    laravel::db::query!("UPDATE invitations SET theme_settings = {settings}")
        .statement()
        .await?;

    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("look.palette", "classic")
        .equals("look.font", "ruqaa");

    // Settings that no longer read show the defaults too.
    laravel::db::query!("UPDATE invitations SET theme_settings = 'not json'")
        .statement()
        .await?;
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("look.palette", "classic");

    Ok(())
}

#[laravel::test]
async fn guests_cannot_change_the_settings(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;

    app.patch(dashboard(&invitation, "/theme-settings"))
        .form([("palette", "night")])
        .await
        .assert_redirect_to("/login");
    app.patch(at(&invitation, &dashboard(&invitation, "/theme-settings")))
        .form([("palette", "night")])
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_theme_may_set_only_known_tokens_to_plain_values(_app: Application) -> laravel::Result<()> {
    let palette = |token: &str, value: &str| Settings {
        palettes: vec![Choice {
            key: "test".into(),
            name: themes::Bilingual {
                en: "Test".into(),
                ar: "تجربة".into(),
            },
            tokens: [(token.to_string(), value.to_string())].into(),
            swatches: vec![],
        }],
        fonts: vec![],
    };

    assert!(palette("--color-paper", "#17130e").check().is_ok());
    assert!(palette("--color-line", "rgba(1, 2, 3, 0.3)").check().is_ok());
    assert!(palette("--font-display-ar", "'Amiri', serif").check().is_err());
    assert!(palette("--radius-field", "0px").check().is_err());
    assert!(palette("--color-paper", "red; } body { display: none").check().is_err());
    assert!(palette("--color-paper", "url(\"x\")").check().is_err());
    assert!(palette("--color-paper", "</style>").check().is_err());
    assert!(palette("--color-paper", "rgba(1, 2, 3, 0.3").check().is_err());
    assert!(palette("--color-paper", "#111) x (").check().is_err());
    assert!(palette("color-scheme", "dark").check().is_ok());
    assert!(palette("color-scheme", "red").check().is_err());

    for theme in themes::library() {
        assert!(theme.settings.check().is_ok());
    }

    Ok(())
}
