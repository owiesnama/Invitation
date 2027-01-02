use app::models::{Invitation, Occasion, User};
use app::support::photos::Photo;
use app::support::share_card::ShareCard;
use app::support::themes::{self, Chosen, Look};
use app::support::wedding::{self, Wedding};
use app::testing::{at, dashboard, update_for_guests};
use laravel::model::update;
use laravel::storage;
use laravel::testing::prelude::*;

const JPEG_START: [u8; 2] = [0xFF, 0xD8];

fn full_details() -> Wedding {
    serde_json::from_value(json!({
        "groom": { "en": "Abdelrahman", "ar": "عبدالرحمن" },
        "bride": { "en": "Maryam", "ar": "مريم" },
        "groom_family": { "en": "The family of Sheikh Ahmed Abdelrahim Alamin", "ar": "آل الشيخ أحمد عبدالرحيم الأمين" },
        "bride_family": { "en": "The family of Osman Mohamed Nour Eldin Ali", "ar": "آل عثمان محمد نور الدين علي" },
        "title": { "en": "Wedding Celebration", "ar": "حفل زفاف" },
        "invite": {
            "en": "By the grace and generosity of Allah, and with hearts full of joy and gratitude, we are delighted to invite you to share the joy of the wedding of",
            "ar": "بفضل الله وكرمه، وبقلوب يملؤها الفرح والامتنان، يسعدنا دعوتكم لمشاركتنا فرحة زفاف",
        },
        "blessing": {
            "en": "Asking Allah to bless them, and to fill their days with affection, mercy and happiness.",
            "ar": "سائلين الله أن يبارك لهما ويبارك عليهما ويجمع بينهما في خير.",
        },
        "closing": { "en": "Your presence completes our joy", "ar": "حضوركم يكتمل به الفرح" },
        "day": "2027-05-20",
        "time_zone": "Asia/Riyadh",
        "agenda": [{
            "title": { "en": "Wedding Celebration", "ar": "حفل الزفاف" },
            "start": "20:00",
            "end": "23:30",
            "place": { "en": "The Grand Garden Hall", "ar": "قاعة الحديقة الكبرى" },
            "address": { "en": "King Abdulaziz Road, Al Olaya, Riyadh", "ar": "طريق الملك عبدالعزيز، حي العليا، الرياض" },
            "map": "https://maps.example.com/?q=grand+garden+hall",
        }],
        "dress_code": { "en": "Formal", "ar": "رسمي" },
        "rsvp_by": { "en": "Please reply by 1 May", "ar": "نرجو الرد قبل ١ مايو" },
    }))
    .expect("the full details are a valid wedding")
}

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

/// Each palette the theme offers with its default font pair, and each font pair with its default palette.
fn every_look(theme: &themes::Theme) -> Vec<Look> {
    every_choice(theme)
        .into_iter()
        .map(|chosen| theme.look(Some(&chosen)))
        .collect()
}

fn every_choice(theme: &themes::Theme) -> Vec<Chosen> {
    let palettes = theme.settings.palettes.iter().map(|palette| Chosen {
        palette: Some(palette.key.clone()),
        font: None,
    });
    let fonts = theme.settings.fonts.iter().map(|font| Chosen {
        palette: None,
        font: Some(font.key.clone()),
    });

    std::iter::once(Chosen::default())
        .chain(palettes)
        .chain(fonts)
        .collect()
}

#[laravel::test]
async fn every_theme_draws_a_share_card_from_any_details(_app: Application) -> laravel::Result<()> {
    let full = full_details();
    let sparse = sparse_details();
    let placeholder = wedding::placeholder();
    let one_name = wedding::placeholder_for(Occasion::Graduation);

    for theme in themes::library() {
        assert!(
            std::path::Path::new(themes::LIBRARY)
                .join(&theme.slug)
                .join("og.svg")
                .exists(),
            "the `{}` theme has no og.svg",
            theme.slug
        );

        for look in every_look(theme) {
            for details in [&full, &sparse, &placeholder, &one_name] {
                let card = ShareCard::of(1, &theme.slug, details, &look)?
                    .draw(details)
                    .unwrap_or_else(|error| {
                        panic!("the `{}` share card did not draw in {look:?}: {error}", theme.slug)
                    });

                assert_eq!(card[..2], JPEG_START, "the `{}` share card is not a JPEG", theme.slug);
                assert!(
                    card.len() < 300 * 1024,
                    "the `{}` share card is too large for WhatsApp in {look:?}",
                    theme.slug
                );
            }
        }
    }

    Ok(())
}

/// The page itself is drawn by the browser; this checks every combination reaches it and the server takes each.
#[laravel::test]
async fn every_theme_shows_its_page_with_any_details_photo_and_look(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let mut invitation = Invitation::factory().create().await?;
    let photo = Photo::prepare(&a_png()).expect("the photo is prepared");

    for theme in themes::library() {
        update!(invitation {
            theme: theme.slug.clone()
        })
        .await?;

        for chosen in every_choice(theme) {
            let look = theme.look(Some(&chosen));
            invitation.choose_look(&theme.slug, chosen).await?;

            for details in [full_details(), sparse_details(), wedding::placeholder()] {
                invitation.save_wedding(&details).await?;

                for with_photo in [false, true] {
                    if with_photo {
                        invitation.replace_photo(&photo).await?;
                    } else {
                        invitation.remove_photo().await?;
                    }
                    invitation.apply_draft().await?;

                    let page = app.get(at(&invitation, "/")).await;
                    let page = page.assert_ok().assert_inertia();
                    page.component("Invitation")
                        .equals("theme", theme.slug.as_str())
                        .equals("look.palette", json!(look.palette))
                        .equals("look.font", json!(look.font))
                        .equals("wedding.groom.en", details.names().first.en);
                    if with_photo {
                        page.equals("photo", format!("/photo.jpg?v={}", photo.version));
                    } else {
                        page.equals("photo", json!(null));
                    }
                }
            }
        }
    }

    Ok(())
}

fn a_png() -> Vec<u8> {
    let mut bytes = Vec::new();
    image::RgbImage::from_pixel(40, 50, [200, 160, 120].into())
        .write_to(&mut std::io::Cursor::new(&mut bytes), image::ImageFormat::Png)
        .expect("a PNG is written");
    bytes
}

#[laravel::test]
async fn the_invitation_links_its_share_card(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;

    app.get(at(&invitation, "/og-card.jpg"))
        .await
        .assert_ok()
        .assert_header("content-type", "image/jpeg");

    let card = ShareCard::of(
        invitation.id,
        "gold",
        &invitation.wedding(),
        &invitation.look("gold", &invitation.allowance().await?),
    )?;
    assert!(card.path().starts_with(&format!("share-cards/{}/", invitation.id)));
    disk.assert_exists(&card.path()).await;
    app.get(at(&invitation, "/")).await.assert_see(&format!(
        r#"<meta property="og:image" content="{}?v={}">"#,
        at(&invitation, "/og-card.jpg"),
        card.version
    ));

    Ok(())
}

#[laravel::test]
async fn the_share_card_follows_the_couples_theme_and_details(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let neighbour = Invitation::factory().create().await?;
    let neighbours_card = ShareCard::of(
        neighbour.id,
        "gold",
        &neighbour.wedding(),
        &neighbour.look("gold", &neighbour.allowance().await?),
    )?;
    neighbours_card.store(&neighbour.wedding()).await?;

    app.patch(dashboard(&invitation, "/theme"))
        .from(&dashboard(&invitation, "/theme"))
        .acting_as(&owner)
        .form([("theme", "emerald")])
        .await
        .assert_redirect_back_without_errors();
    update_for_guests(&app, &invitation).await?;

    let emerald = ShareCard::of(
        invitation.id,
        "emerald",
        &invitation.wedding(),
        &invitation.look("emerald", &invitation.allowance().await?),
    )?;
    disk.assert_exists(&emerald.path()).await;
    app.get(at(&invitation, "/"))
        .await
        .assert_see(&format!("og-card.jpg?v={}", emerald.version));

    let sparse = sparse_details();
    app.put(dashboard(&invitation, "/draft"))
        .acting_as(&owner)
        .json(serde_json::to_value(&sparse)?)
        .await
        .assert_ok();
    update_for_guests(&app, &invitation).await?;

    let updated = ShareCard::of(
        invitation.id,
        "emerald",
        &sparse,
        &invitation.look("emerald", &invitation.allowance().await?),
    )?;
    assert_ne!(updated.version, emerald.version);
    disk.assert_exists(&updated.path()).await;
    disk.assert_missing(&emerald.path()).await;
    disk.assert_exists(&neighbours_card.path()).await;
    app.get(at(&invitation, "/"))
        .await
        .assert_see(&format!("og-card.jpg?v={}", updated.version));

    Ok(())
}

#[laravel::test]
async fn only_the_couple_can_see_the_card_of_a_theme_they_have_not_chosen(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let stranger = User::factory().create().await?;
    let burgundy = ShareCard::of(
        invitation.id,
        "burgundy",
        &invitation.wedding(),
        &invitation.look("burgundy", &invitation.allowance().await?),
    )?;

    app.get(at(&invitation, "/og-card.jpg?theme=burgundy"))
        .await
        .assert_ok();
    disk.assert_missing(&burgundy.path()).await;

    app.get(dashboard(&invitation, "/share-card?theme=burgundy"))
        .acting_as(&stranger)
        .await
        .assert_forbidden();
    disk.assert_missing(&burgundy.path()).await;

    app.get(dashboard(&invitation, "/share-card?theme=burgundy"))
        .acting_as(&owner)
        .await
        .assert_ok();
    disk.assert_exists(&burgundy.path()).await;

    Ok(())
}
