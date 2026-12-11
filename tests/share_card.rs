use app::models::User;
use app::support::share_card::ShareCard;
use app::support::themes;
use app::support::wedding::{self, Wedding};
use laravel::storage;
use laravel::testing::prelude::*;

const JPEG_START: [u8; 2] = [0xFF, 0xD8];

fn sparse_details() -> Wedding {
    serde_json::from_value(json!({
        "groom": { "en": "Muhammad Abdelrahman Alhassan", "ar": "محمد عبدالرحمن الحسن" },
        "bride": { "en": "Huda", "ar": "هدى" },
        "groom_family": { "en": null, "ar": null },
        "bride_family": { "en": null, "ar": null },
        "title": { "en": null, "ar": null },
        "invite": { "en": null, "ar": null },
        "blessing": { "en": null, "ar": null },
        "closing": { "en": null, "ar": null },
        "day": "2027-03-04",
        "time_zone": "Africa/Khartoum",
        "agenda": [{
            "title": { "en": "Dinner", "ar": "العشاء" },
            "start": "20:00",
            "end": null,
            "place": { "en": null, "ar": null },
            "address": { "en": null, "ar": null },
            "map": null,
        }],
        "dress_code": { "en": null, "ar": null },
        "rsvp_by": { "en": null, "ar": null },
    }))
    .expect("the sparse details are a valid wedding")
}

#[laravel::test]
async fn every_theme_draws_a_share_card_from_any_details(_app: Application) -> laravel::Result<()> {
    let full = wedding::current().await?;
    let sparse = sparse_details();

    for theme in themes::library() {
        assert!(
            std::path::Path::new(themes::LIBRARY)
                .join(&theme.slug)
                .join("og.svg")
                .exists(),
            "the `{}` theme has no og.svg",
            theme.slug
        );

        for details in [&full, &sparse] {
            let card = ShareCard::of(&theme.slug, details)?
                .draw(details)
                .unwrap_or_else(|error| panic!("the `{}` share card did not draw: {error}", theme.slug));

            assert_eq!(card[..2], JPEG_START, "the `{}` share card is not a JPEG", theme.slug);
            assert!(
                card.len() < 300 * 1024,
                "the `{}` share card is too large for WhatsApp",
                theme.slug
            );
        }
    }

    Ok(())
}

#[laravel::test]
async fn the_invitation_links_its_share_card(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;

    app.get("/og-card.jpg")
        .await
        .assert_ok()
        .assert_header("content-type", "image/jpeg");

    let card = ShareCard::of("gold", &wedding::current().await?)?;
    disk.assert_exists(&card.path()).await;
    app.get("/").await.assert_see(&format!(
        r#"<meta property="og:image" content="http://localhost:8000/og-card.jpg?v={}">"#,
        card.version
    ));

    Ok(())
}

#[laravel::test]
async fn the_share_card_follows_the_couples_theme_and_details(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let admin = User::factory().create().await?;

    app.patch("/admin/theme")
        .from("/admin/theme")
        .acting_as(&admin)
        .form([("theme", "emerald")])
        .await
        .assert_redirect_back_without_errors();

    let emerald = ShareCard::of("emerald", &wedding::current().await?)?;
    disk.assert_exists(&emerald.path()).await;
    app.get("/")
        .await
        .assert_see(&format!("og-card.jpg?v={}", emerald.version));

    let sparse = sparse_details();
    app.patch("/admin/wedding")
        .acting_as(&admin)
        .json(serde_json::to_value(&sparse)?)
        .await
        .assert_redirect();

    let updated = ShareCard::of("emerald", &sparse)?;
    assert_ne!(updated.version, emerald.version);
    disk.assert_exists(&updated.path()).await;
    disk.assert_missing(&emerald.path()).await;
    app.get("/")
        .await
        .assert_see(&format!("og-card.jpg?v={}", updated.version));

    Ok(())
}

#[laravel::test]
async fn only_the_couple_can_see_the_card_of_a_theme_they_have_not_chosen(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let admin = User::factory().create().await?;
    let details = wedding::current().await?;

    app.get("/og-card.jpg?theme=burgundy").await.assert_ok();
    disk.assert_missing(&ShareCard::of("burgundy", &details)?.path()).await;

    app.get("/og-card.jpg?theme=burgundy")
        .acting_as(&admin)
        .await
        .assert_ok();
    disk.assert_exists(&ShareCard::of("burgundy", &details)?.path()).await;

    Ok(())
}
