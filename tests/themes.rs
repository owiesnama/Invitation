use std::path::Path;

use app::models::{Invitation, User};
use app::support::themes;
use app::testing::{at, dashboard, update_for_guests};
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_see_the_gold_theme_until_the_couple_choose_another(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("theme", "gold");

    Ok(())
}

#[laravel::test]
async fn every_theme_in_the_library_has_a_layout_and_a_description(_app: Application) -> laravel::Result<()> {
    let library = themes::library();

    assert_eq!(library[0].slug, "gold");
    // A theme whose theme.json doesn't read, settings included, is skipped, so every folder must have made it in.
    let folders = std::fs::read_dir("resources/js/themes")?
        .flatten()
        .filter(|folder| folder.path().join("theme.json").exists())
        .count();
    assert!(folders >= 20);
    assert_eq!(library.len(), folders);

    for theme in library {
        assert!(
            Path::new("resources/js/themes")
                .join(&theme.slug)
                .join("Theme.vue")
                .exists(),
            "the `{}` theme has no Theme.vue",
            theme.slug
        );
        assert!(!theme.name.en.is_empty() && !theme.name.ar.is_empty());
        assert!(!theme.swatches.is_empty());
    }

    Ok(())
}

#[laravel::test]
async fn every_theme_offers_the_rsvp_form_while_rsvps_are_open(_app: Application) -> laravel::Result<()> {
    for theme in themes::library() {
        let layout = std::fs::read_to_string(Path::new("resources/js/themes").join(&theme.slug).join("Theme.vue"))?;

        assert!(
            layout.contains("<RsvpForm"),
            "the `{}` theme has no RSVP form",
            theme.slug
        );
        assert!(
            layout.contains(r#"<section v-if="rsvpsOpen" id="rsvp""#),
            "the `{}` theme doesn't show its RSVP form only while RSVPs are open",
            theme.slug
        );
    }

    Ok(())
}

#[laravel::test]
async fn the_couple_choose_the_theme_their_guests_see(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    app.get(dashboard(&invitation, "/edit"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Dashboard/Builder")
        .equals("active_theme", "gold")
        .equals("themes.0.slug", "gold")
        .has("themes.1.name.ar");

    app.patch(dashboard(&invitation, "/theme"))
        .from(&dashboard(&invitation, "/edit"))
        .acting_as(&owner)
        .form([("theme", "emerald")])
        .await
        .assert_redirect_back_without_errors();
    update_for_guests(&app, &invitation).await?;

    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("theme", "emerald");
    app.get(dashboard(&invitation, "/edit"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("active_theme", "emerald");

    app.patch(dashboard(&invitation, "/theme"))
        .from(&dashboard(&invitation, "/edit"))
        .acting_as(&owner)
        .form([("theme", "minimal")])
        .await
        .assert_redirect_back_without_errors();
    update_for_guests(&app, &invitation).await?;

    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("theme", "minimal");

    Ok(())
}

#[laravel::test]
async fn a_theme_that_is_not_in_the_library_is_refused(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    app.patch(dashboard(&invitation, "/theme"))
        .from(&dashboard(&invitation, "/edit"))
        .acting_as(&owner)
        .form([("theme", "../../etc")])
        .await
        .assert_redirect_back_with_errors(&["theme"]);

    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("theme", "gold");

    Ok(())
}

#[laravel::test]
async fn guests_cannot_change_the_theme(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    app.patch(dashboard(&invitation, "/theme"))
        .form([("theme", "emerald")])
        .await
        .assert_redirect_to("/login");

    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("theme", "gold");

    Ok(())
}

#[laravel::test]
async fn only_the_couple_can_preview_a_theme_before_choosing_it(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let stranger = User::factory().create().await?;

    app.get(dashboard(&invitation, "/preview?theme=blush"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Invitation")
        .equals("theme", "blush")
        .equals("previewing", true);

    app.get(dashboard(&invitation, "/preview?theme=nothing"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("theme", "gold");

    app.get(dashboard(&invitation, "/preview?theme=blush"))
        .acting_as(&stranger)
        .await
        .assert_forbidden();

    app.get(at(&invitation, "/?theme=blush"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("theme", "gold")
        .equals("previewing", false);

    Ok(())
}
