use std::path::Path;

use app::models::User;
use app::support::themes;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_see_the_gold_theme_until_the_couple_choose_another(app: Application) {
    app.get("/").await.assert_inertia().equals("theme", "gold");
}

#[laravel::test]
async fn every_theme_in_the_library_has_a_layout_and_a_description(_app: Application) {
    let library = themes::library();

    assert_eq!(library[0].slug, "gold");
    assert!(library.len() >= 20);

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
}

#[laravel::test]
async fn the_couple_choose_the_theme_their_guests_see(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.get("/admin/theme")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Theme")
        .equals("active_theme", "gold")
        .equals("themes.0.slug", "gold")
        .has("themes.1.name.ar");

    app.patch("/admin/theme")
        .from("/admin/theme")
        .acting_as(&admin)
        .form([("theme", "emerald")])
        .await
        .assert_redirect_back_without_errors();

    app.get("/").await.assert_inertia().equals("theme", "emerald");
    app.get("/admin/theme")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("active_theme", "emerald");

    app.patch("/admin/theme")
        .from("/admin/theme")
        .acting_as(&admin)
        .form([("theme", "minimal")])
        .await
        .assert_redirect_back_without_errors();

    app.get("/").await.assert_inertia().equals("theme", "minimal");

    Ok(())
}

#[laravel::test]
async fn a_theme_that_is_not_in_the_library_is_refused(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.patch("/admin/theme")
        .from("/admin/theme")
        .acting_as(&admin)
        .form([("theme", "../../etc")])
        .await
        .assert_redirect_back_with_errors(&["theme"]);

    app.get("/").await.assert_inertia().equals("theme", "gold");

    Ok(())
}

#[laravel::test]
async fn guests_cannot_change_the_theme(app: Application) {
    app.patch("/admin/theme")
        .form([("theme", "emerald")])
        .await
        .assert_redirect_to("/admin/login");

    app.get("/").await.assert_inertia().equals("theme", "gold");
}

#[laravel::test]
async fn only_the_couple_can_preview_a_theme_before_choosing_it(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.get("/?theme=blush")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("theme", "blush");

    app.get("/?theme=blush").await.assert_inertia().equals("theme", "gold");
    app.get("/?theme=nothing")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("theme", "gold");

    Ok(())
}
