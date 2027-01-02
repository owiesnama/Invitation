use app::models::{Invitation, InvitationStatus, Rsvp, User, Wish, WishStatus};
use app::support::share_card::{ShareCard, Size};
use app::support::themes;
use app::support::wedding::{self, Name};
use app::testing::{at, dashboard};
use laravel::model::update;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const CREATE: &str = "/dashboard/invitations/create";

fn cookie_names(response: &TestResponse) -> Vec<String> {
    response
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|value| value.to_str().ok())
        .filter_map(|value| value.split_once('=').map(|(name, _)| name.to_string()))
        .collect()
}

#[laravel::test]
async fn the_gallery_lists_every_theme_in_each_language(app: Application) {
    for (path, lang, dir, title, name) in [
        ("/templates", "ar", "rtl", "تصاميم الدعوات · مرحب", "الذهبي"),
        ("/en/templates", "en", "ltr", "Invitation designs · Marhab", "Gold"),
    ] {
        let response = app.get(path).await;
        response
            .assert_ok()
            .assert_see(&format!(r#"<html lang="{lang}" dir="{dir}">"#))
            .assert_dont_see(r#"name="robots""#);
        let html = response.text();
        for alternate in [
            r#"rel="alternate" href="http://localhost:8000/templates" hreflang="ar""#,
            r#"rel="alternate" href="http://localhost:8000/en/templates" hreflang="en""#,
            r#"rel="alternate" href="http://localhost:8000/templates" hreflang="x-default""#,
        ] {
            assert!(html.contains(alternate), "{path} names {alternate}\n\n{html}");
        }
        app.get(path)
            .await
            .assert_head()
            .title(title)
            .has("description")
            .link("canonical", &format!("http://localhost:8000{path}"));

        let page = response.assert_inertia();
        page.component("Marketing/Templates")
            .equals("lang", lang)
            .equals(
                "other_language",
                if lang == "ar" { "/en/templates" } else { "/templates" },
            )
            .has_count("themes", themes::library().len())
            .equals("themes.0.slug", "gold")
            .equals("themes.0.name", name)
            .equals(
                "themes.0.demo",
                if lang == "ar" {
                    "/templates/gold"
                } else {
                    "/en/templates/gold"
                },
            );
        for (index, theme) in themes::library().iter().enumerate() {
            let card = ShareCard::demo(&theme.slug).unwrap().expect("a theme has a demo card");
            page.equals(&format!("themes.{index}.slug"), theme.slug.as_str())
                .equals(
                    &format!("themes.{index}.picture"),
                    format!("/templates/{}/card.jpg?v={}&size=half", theme.slug, card.version),
                );
        }
    }
}

#[laravel::test]
async fn each_theme_says_which_packages_include_it(app: Application) {
    let page = app.get("/en/templates").await;
    let page = page.assert_inertia();
    let index = |slug: &str| {
        themes::library()
            .iter()
            .position(|theme| theme.slug == slug)
            .expect("the theme is in the library")
    };

    // Gold is one of Basic's eight, so every package has it; Emerald only Standard and Premium.
    page.equals(&format!("themes.{}.in_every_package", index("gold")), true)
        .equals(
            &format!("themes.{}.packages", index("gold")),
            json!(["Basic", "Standard", "Premium"]),
        )
        .equals(&format!("themes.{}.in_every_package", index("emerald")), false)
        .equals(
            &format!("themes.{}.packages", index("emerald")),
            json!(["Standard", "Premium"]),
        );
    app.get("/templates").await.assert_inertia().equals(
        &format!("themes.{}.packages", index("emerald")),
        json!(["مميّزة", "فاخرة"]),
    );
}

#[laravel::test]
async fn every_theme_has_a_demo_in_each_language_with_the_sample_details(app: Application) {
    let sample = wedding::sample();

    for theme in themes::library() {
        for (lang, prefix, title, start) in [
            (
                "ar",
                "",
                format!("تصميم {} · مرحب", theme.name.ar),
                format!("/start?from=demo&theme={}", theme.slug),
            ),
            (
                "en",
                "/en",
                format!("{} design · Marhab", theme.name.en),
                format!("/start?from=demo&lang=en&theme={}", theme.slug),
            ),
        ] {
            let path = format!("{prefix}/templates/{}", theme.slug);
            let response = app.get(&path).await;
            response
                .assert_ok()
                .assert_see(&format!(r#"<html lang="{lang}""#))
                .assert_see("fonts.googleapis.com")
                .assert_dont_see(r#"name="robots""#);
            response
                .assert_inertia()
                .component("Marketing/Demo")
                .equals("lang", lang)
                .equals("theme", theme.slug.as_str())
                .equals("wedding.groom.en", sample.names().first.en)
                .equals("wedding.bride.ar", sample.names().second.expect("a couple").ar)
                .equals("wedding.day", "2031-04-17")
                .equals("photo", json!(null))
                .equals("music", json!(null))
                .equals("own_wish", json!(null))
                .equals("wish_media", json!(["photo", "audio", "video"]))
                .has_count("approved_wishes", 3)
                .equals("start", start.as_str())
                .equals("gallery", format!("{prefix}/templates").as_str());
            app.get(&path)
                .await
                .assert_head()
                .title(&title)
                .link("canonical", &format!("http://localhost:8000{path}"))
                .meta(
                    "og:image",
                    &format!(
                        "http://localhost:8000/templates/{}/card.jpg?v={}",
                        theme.slug,
                        ShareCard::demo(&theme.slug).unwrap().unwrap().version
                    ),
                );
        }
    }
}

#[laravel::test]
async fn an_unknown_theme_has_no_demo_and_no_card(app: Application) {
    for path in [
        "/templates/no-such-theme",
        "/en/templates/no-such-theme",
        "/templates/no-such-theme/card.jpg",
        "/en/templates/gold/card.jpg",
    ] {
        app.get(path).await.assert_not_found();
    }
}

/// Only a full load links the themes' faces, so a visit from the gallery or the landing page becomes one.
#[laravel::test]
async fn an_inertia_visit_to_a_demo_becomes_a_full_load(app: Application) {
    app.get("/en/templates/emerald")
        .header("x-inertia", "true")
        .await
        .assert_status(409)
        .assert_header("x-inertia-location", "http://localhost:8000/en/templates/emerald");
}

/// A demo must never show a real couple's details: with an invitation, its wishes, answers and package in the
/// database, none of their words reach any demo or the gallery.
#[laravel::test]
async fn a_demo_shows_nothing_of_any_invitation(app: Application) -> laravel::Result<()> {
    let mut invitation = Invitation::factory().create().await?;
    let mut details = wedding::sample();
    details.groom = Some(Name {
        en: "Zebedee-Groom".to_string(),
        ar: "زبدي-العريس".to_string(),
    });
    details.bride.as_mut().expect("a bride").en = "Quintessa-Bride".to_string();
    invitation.save_wedding(&details).await?;
    Wish::factory()
        .for_(Wish::invitation, &invitation)
        .state(|wish, _| {
            wish.name("Xanthippe-Guest")
                .message("A wish from the real invitation")
                .status(WishStatus::Approved)
        })
        .create()
        .await?;
    Rsvp::factory()
        .for_(Rsvp::invitation, &invitation)
        .state(|rsvp, _| rsvp.name("Ozymandias-Answer"))
        .create()
        .await?;
    app.command(&format!(
        "package:grant {} premium --paid=349 --note=x",
        invitation.slug
    ))
    .await
    .assert_successful();

    for path in [
        "/templates",
        "/en/templates",
        "/templates/gold",
        "/en/templates/gold",
        "/pricing",
        "/en/pricing",
        "/",
        "/en",
    ] {
        let page = app.get(path).await.text();
        for word in [
            "Zebedee",
            "زبدي",
            "Quintessa",
            "Xanthippe",
            "A wish from the real invitation",
            "Ozymandias",
            &invitation.slug,
        ] {
            assert!(!page.contains(word), "{path} shows «{word}»");
        }
    }

    Ok(())
}

/// A demo writes nothing: it sets no cookie but those every page sets, and its forms have nowhere to send to at the platform's
/// host.
#[laravel::test]
async fn a_demo_stores_nothing(app: Application) -> laravel::Result<()> {
    let demo = app.get("/templates/gold").await;
    demo.assert_ok();
    // The session's and the forms' token, as every web page sets them; nothing of the demo's own.
    let mut cookies = cookie_names(&demo);
    cookies.sort();
    assert_eq!(cookies, ["XSRF-TOKEN", "laravel_session"]);
    let mut landing = cookie_names(&app.get("/").await);
    landing.sort();
    assert_eq!(cookies, landing);

    for path in ["/wishes", "/rsvps", "/templates/gold/wishes", "/templates/gold/rsvps"] {
        let response = app
            .post(path)
            .with_cookies_from(&demo)
            .form([("name", "A visitor"), ("message", "Hello"), ("attending", "1")])
            .await;
        assert!(
            [404, 405, 419].contains(&response.status().as_u16()),
            "{path} answered {}",
            response.status()
        );
    }
    assert_eq!(Wish::query().count().await?, 0);
    assert_eq!(Rsvp::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_demos_card_is_drawn_once_in_both_sizes_without_a_session(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let card = ShareCard::demo("emerald")?.expect("emerald has a demo card");
    let full = format!("/templates/emerald/card.jpg?v={}", card.version);
    let half = format!("{full}&size=half");

    for (link, path, width) in [
        (&full, card.path_at(Size::Full), 1200),
        (&half, card.path_at(Size::Half), 600),
    ] {
        let response = app.get(link).await;
        response
            .assert_ok()
            .assert_header("content-type", "image/jpeg")
            .assert_header("cache-control", "public, max-age=31536000, s-maxage=300, immutable")
            .assert_header_missing("set-cookie");
        assert!(path.starts_with("share-cards/demos/emerald/"), "{path}");
        disk.assert_exists(&path).await;
        let drawn = image::load_from_memory(response.bytes())?;
        assert_eq!(drawn.width(), width);

        // Served again from storage, as drawn.
        app.get(link).await.assert_ok();
        assert_eq!(storage::get(&path).await?, response.bytes().to_vec());
    }

    // An older version's link still gets the current card, kept only briefly.
    app.get("/templates/emerald/card.jpg?v=old")
        .await
        .assert_ok()
        .assert_header("cache-control", "public, max-age=300");

    Ok(())
}

fn age(path: &str, minutes: u64) {
    let file = storage::path(path).unwrap().expect("the fake disk is local");
    std::fs::File::options()
        .write(true)
        .open(file)
        .and_then(|file| file.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(minutes * 60)))
        .expect("the card's time is set");
}

/// Another release may still be serving an older version for a few minutes, so only a card drawn before that goes,
/// and nothing outside the demo's own folder, such as an invitation's cards.
#[laravel::test]
async fn a_redrawn_demo_card_replaces_only_the_settled_old_ones(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let card = ShareCard::demo("gold")?.expect("gold has a demo card");
    let settled = "share-cards/demos/gold/gold-0123456789abcdef.jpg";
    let settled_half = "share-cards/demos/gold/gold-0123456789abcdef-half.jpg";
    let fresh = "share-cards/demos/gold/gold-fedcba9876543210.jpg";
    let invitations = "share-cards/1/gold-0123456789abcdef.jpg";
    for old in [settled, settled_half, fresh, invitations] {
        storage::put(old, b"an older card".to_vec()).await?;
    }
    for old in [settled, settled_half, invitations] {
        age(old, 60);
    }

    app.get("/templates/gold/card.jpg?size=half").await.assert_ok();

    disk.assert_exists(&card.path_at(Size::Half)).await;
    disk.assert_missing(settled).await;
    disk.assert_missing(settled_half).await;
    disk.assert_exists(fresh).await;
    disk.assert_exists(invitations).await;

    Ok(())
}

#[laravel::test]
async fn any_other_size_is_the_full_card(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    for size in ["junk", "HALF", "", "quarter"] {
        let response = app.get(format!("/templates/gold/card.jpg?size={size}")).await;
        response.assert_ok();
        assert_eq!(image::load_from_memory(response.bytes())?.width(), 1200, "size={size}");
    }

    Ok(())
}

fn with_sign_up_closed() -> Application {
    app::testing::configure()
        .with_envs([("REGISTRATION_OPEN", "false"), ("SUPPORT_WHATSAPP", "999123456789")])
        .create()
}

/// While sign-up is closed, a demo's button asks a visitor to join, and the theme they chose goes into the message.
#[laravel::test(app = with_sign_up_closed)]
async fn with_sign_up_closed_a_demo_asks_to_join_in_its_theme(app: Application) -> laravel::Result<()> {
    app.get("/templates/emerald")
        .await
        .assert_inertia()
        .equals("asks_to_join", true)
        .equals("start", "/start?from=demo&theme=emerald");
    let customer = User::factory().create().await?;
    app.get("/templates/emerald")
        .acting_as(&customer)
        .await
        .assert_inertia()
        .equals("asks_to_join", false);

    app.get("/start?from=demo&theme=emerald")
        .await
        .assert_redirect_to("/?theme=emerald#join");
    app.get("/start?from=demo&lang=en&theme=emerald")
        .await
        .assert_redirect_to("/en?theme=emerald#join");
    app.get("/start?from=demo&theme=no-such-theme")
        .await
        .assert_redirect_to("/#join");

    app.get("/en?theme=emerald").await.assert_inertia().equals(
        "join.whatsapp",
        "https://wa.me/999123456789?text=Hello%2C%20I%20would%20like%20to%20join%20Marhab%20to%20make%20an%20invitation%20in%20the%20Emerald%20night%20design.",
    );
    app.get("/en?theme=no-such-theme").await.assert_inertia().equals(
        "join.whatsapp",
        "https://wa.me/999123456789?text=Hello%2C%20I%20would%20like%20to%20join%20Marhab%20to%20make%20an%20invitation.",
    );
    app.get("/en?theme=emerald")
        .await
        .assert_head()
        .link("canonical", "http://localhost:8000/en");

    Ok(())
}

#[laravel::test]
async fn with_sign_up_open_a_demo_offers_its_design(app: Application) {
    app.get("/templates/emerald")
        .await
        .assert_inertia()
        .equals("asks_to_join", false);
}

/// The wall never shows a wish sent after the day it is for.
#[laravel::test]
async fn the_sample_wishes_were_sent_before_the_sample_day(app: Application) {
    let day = wedding::sample().day.to_string();
    let page = app.get("/en/templates/gold").await;
    let page = page.assert_inertia();
    for index in 0..3 {
        let sent = page
            .prop(&format!("approved_wishes.{index}.created_at"))
            .and_then(|sent| sent.as_str())
            .expect("a time")
            .to_string();
        assert!(
            sent[..10] < *day.as_str(),
            "wish {index} was sent {sent}, not before {day}"
        );
    }
}

#[laravel::test]
async fn the_sample_details_are_a_valid_wedding_well_ahead(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.status(InvitationStatus::Draft))
        .create()
        .await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let sample = wedding::sample();

    app.patch(dashboard(&invitation, "/details"))
        .from(&dashboard(&invitation, "/edit"))
        .acting_as(&owner)
        .json(serde_json::to_value(&sample)?)
        .await
        .assert_redirect_back_without_errors();

    // The countdown would run out and the demo say the wedding took place: move the day on a year before it arrives.
    assert!(
        sample.day > laravel::time::today().plus(laravel::time::ToSpan::years(1)),
        "the sample's day, {}, is less than a year away",
        sample.day
    );
    assert!(
        sample
            .agenda
            .iter()
            .all(|item| item.map.is_none() && item.address.ar.is_none() && item.address.en.is_none())
    );

    Ok(())
}

#[laravel::test]
async fn the_landing_page_shows_six_themes_and_leads_to_the_gallery(app: Application) {
    app.get("/en")
        .await
        .assert_inertia()
        .has_count("themes", 6)
        .equals("themes.0.demo", "/en/templates/gold")
        .equals("theme_count", themes::library().len())
        .missing("themes.0.packages")
        .missing("themes.0.in_every_package")
        .equals("gallery", "/en/templates");
    app.get("/")
        .await
        .assert_inertia()
        .equals("themes.0.demo", "/templates/gold")
        .equals("gallery", "/templates");
}

#[laravel::test]
async fn the_landing_page_has_a_live_demo_in_its_phone_and_an_example_link(app: Application) {
    for (path, demo, picture) in [
        ("/", "/templates/gold", "/live/gold-ar.jpg"),
        ("/en", "/en/templates/gold", "/live/gold-en.jpg"),
    ] {
        let src = format!("{demo}?frame=1");
        app.get(path)
            .await
            .assert_inertia()
            .equals("live.src", src.as_str())
            .equals("live.picture", picture)
            .equals("live.demo", demo)
            .equals("shared_link.title", "دعوة زفاف يوسف وسارة");
        assert!(
            std::path::Path::new("public").join(&picture[1..]).is_file(),
            "{picture}"
        );

        app.get(&src)
            .await
            .assert_ok()
            .assert_inertia()
            .component("Marketing/Demo")
            .equals("framed", true);
        app.get(demo).await.assert_inertia().equals("framed", false);
    }
}

#[laravel::test]
async fn a_theme_from_a_demo_is_preselected_and_the_invitation_starts_in_it(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;

    app.get("/start?from=demo&theme=emerald")
        .acting_as(&customer)
        .await
        .assert_redirect_to("/dashboard/invitations/create?theme=emerald");
    app.get(format!("{CREATE}?theme=emerald"))
        .acting_as(&customer)
        .await
        .assert_inertia()
        .component("Dashboard/CreateInvitation")
        .equals("theme", "emerald")
        .has_count("themes", themes::library().len());
    app.get(format!("{CREATE}?theme=no-such-theme"))
        .acting_as(&customer)
        .await
        .assert_inertia()
        .equals("theme", "gold");

    app.post("/dashboard/invitations")
        .acting_as(&customer)
        .from(CREATE)
        .form([("slug", "layla-and-adam"), ("theme", "emerald")])
        .await
        .assert_redirect_to("/dashboard/invitations/layla-and-adam/edit");
    let created = Invitation::find_by_slug("layla-and-adam").await?.expect("created");
    assert_eq!(created.active_theme(), "emerald");

    app.post("/dashboard/invitations")
        .acting_as(&customer)
        .from(CREATE)
        .form([("slug", "huda-and-omar"), ("theme", "no-such-theme")])
        .await
        .assert_redirect_to("/dashboard/invitations/huda-and-omar/edit");
    let fallen_back = Invitation::find_by_slug("huda-and-omar").await?.expect("created");
    assert_eq!(fallen_back.active_theme(), "gold");

    Ok(())
}

/// The names keep the language they were typed in; the other language, and a day not given, stay for the couple to fill.
#[laravel::test]
async fn an_invitation_starts_from_what_was_tried_on_the_landing_page(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;

    app.post("/dashboard/invitations")
        .acting_as(&customer)
        .form([
            ("slug", "layla-and-adam"),
            ("occasion", "engagement"),
            ("groom", "آدم"),
            ("bride", "Layla"),
            ("day", "2030-05-09"),
        ])
        .await
        .assert_redirect_to("/dashboard/invitations/layla-and-adam/edit");
    let created = Invitation::find_by_slug("layla-and-adam").await?.expect("created");
    assert!(created.details.is_none(), "nothing is applied yet");
    let draft = created.wedding_draft().expect("a draft");
    assert_eq!(draft.groom.ar.as_deref(), Some("آدم"));
    assert_eq!(draft.bride.en.as_deref(), Some("Layla"));
    assert_eq!(draft.day, Some(laravel::time::civil::date(2030, 5, 9)));
    assert_eq!(draft.missing(created.occasion), ["groom.en", "bride.ar"]);
    assert_eq!(
        draft.title.ar,
        wedding::placeholder_for(created.occasion).title.ar,
        "in the occasion's words"
    );

    for (slug, groom) in [("only-a-name", "Adam"), ("nothing-tried", "")] {
        app.post("/dashboard/invitations")
            .acting_as(&customer)
            .form([("slug", slug), ("groom", groom), ("bride", ""), ("day", "")])
            .await
            .assert_redirect_to(format!("/dashboard/invitations/{slug}/edit"));
    }
    let named = Invitation::find_by_slug("only-a-name").await?.expect("created");
    assert!(
        named
            .wedding_draft()
            .expect("a draft")
            .missing(named.occasion)
            .contains(&"day".to_string())
    );
    let plain = Invitation::find_by_slug("nothing-tried").await?.expect("created");
    assert!(plain.draft.is_none());

    // An occasion with one name takes only the day.
    app.post("/dashboard/invitations")
        .acting_as(&customer)
        .form([
            ("slug", "a-graduation"),
            ("occasion", "graduation"),
            ("groom", "Adam"),
            ("bride", "Layla"),
            ("day", "2030-05-09"),
        ])
        .await
        .assert_redirect_to("/dashboard/invitations/a-graduation/edit");
    let graduation = Invitation::find_by_slug("a-graduation").await?.expect("created");
    let draft = graduation.wedding_draft().expect("a draft");
    assert_eq!(draft.missing(graduation.occasion), ["honoree.ar", "honoree.en"]);
    assert!(draft.groom.en.is_none() && draft.bride.en.is_none());

    app.post("/dashboard/invitations")
        .acting_as(&customer)
        .from(CREATE)
        .form([("slug", "too-long"), ("groom", "a".repeat(121).as_str())])
        .await
        .assert_invalid(&["groom"]);
    assert!(Invitation::find_by_slug("too-long").await?.is_none());

    Ok(())
}

/// Signed out with sign-up open, the theme chosen from a demo survives signing up and verifying in the same browser.
#[laravel::test]
async fn a_visitor_signs_up_and_lands_on_creating_in_the_theme_they_chose(app: Application) -> laravel::Result<()> {
    let start = app.get("/start?from=demo&theme=emerald").await;
    start.assert_redirect_to("/dashboard/invitations/create?theme=emerald");
    let intended = app
        .get("/dashboard/invitations/create?theme=emerald")
        .with_cookies_from(&start)
        .await;
    intended.assert_redirect_to("/login");

    let signed_up = app
        .post("/register")
        .with_cookies_from(&intended)
        .form([
            ("name", "Sara"),
            ("email", "sara@example.com"),
            ("password", "a long enough password"),
            ("password_confirmation", "a long enough password"),
        ])
        .await;
    let mut user = User::query()
        .filter(User::email.eq("sara@example.com"))
        .first()
        .await?
        .expect("signed up");
    update!(user {
        email_verified_at: Some(laravel::now().timestamp()),
    })
    .await?;

    app.get("/verify-email")
        .with_cookies_from(&signed_up)
        .await
        .assert_redirect_to("/dashboard/invitations/create?theme=emerald");

    Ok(())
}

/// A demo opens in its address's language and must leave the one a guest chose on a real invitation alone, so
/// `useInvitation` reads and writes `wedding-lang` only when it isn't given a starting language.
#[test]
fn a_starting_language_leaves_the_guests_choice_alone() {
    let source = std::fs::read_to_string("resources/js/invitation/useInvitation.ts").expect("useInvitation is read");
    let lines: Vec<&str> = source.lines().collect();

    assert!(source.contains("const remembers = startLang === null;"));
    for (index, line) in lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.contains("localStorage"))
    {
        let guarded = lines[index.saturating_sub(4)..index]
            .iter()
            .any(|before| before.contains("if (remembers)") || before.contains("if (!remembers) return;"));
        assert!(
            guarded,
            "line {} uses localStorage without the guard: {line}",
            index + 1
        );
    }

    let demo = std::fs::read_to_string("resources/js/pages/Marketing/Demo.vue").expect("the demo is read");
    assert!(demo.contains("provide(START_LANG, props.lang);"));
    assert!(demo.contains("provide(PREVIEWING, true);"));
    assert!(demo.contains("provide(DEMO, true);"));
}

#[laravel::test]
async fn the_marketing_pages_are_not_at_an_invitations_host(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    for path in [
        "/templates",
        "/en/templates",
        "/templates/gold",
        "/templates/gold/card.jpg",
    ] {
        app.get(at(&invitation, path)).await.assert_not_found();
    }

    Ok(())
}

/// A demo is for a wedding unless its address asks for a graduation, whose one name takes the couple's place, and
/// the choice goes with the visitor to creating their own.
#[laravel::test]
async fn a_demo_can_be_seen_with_one_name(app: Application) -> laravel::Result<()> {
    for (page, wishes_name) in [
        ("/templates/gold?occasion=graduation", "ليان"),
        ("/en/templates/gold?occasion=graduation", "Layan"),
    ] {
        let demo = app.get(page).await;
        demo.assert_ok();
        let props = demo.assert_inertia();
        props
            .equals("occasion", "graduation")
            .equals("wedding.honoree.en", "Layan")
            .missing("wedding.groom")
            .missing("wedding.bride");
        let html = demo.text();
        assert!(html.contains(wishes_name));
        for word in ["زفاف", "Yousif", "Sara", "marriage"] {
            assert!(!html.contains(word), "{page} says {word}");
        }
    }

    for page in ["/templates/gold", "/templates/gold?occasion=funeral"] {
        app.get(page)
            .await
            .assert_inertia()
            .equals("occasion", "wedding")
            .equals("start", "/start?from=demo&theme=gold")
            .equals("demos.1.href", "/templates/gold?occasion=graduation");
    }

    let customer = User::factory().create().await?;
    app.get("/start?from=demo&theme=gold&occasion=graduation")
        .acting_as(&customer)
        .await
        .assert_redirect_to(format!("{CREATE}?theme=gold&occasion=graduation"));
    app.get("/start?from=demo&theme=gold&occasion=funeral")
        .acting_as(&customer)
        .await
        .assert_redirect_to(format!("{CREATE}?theme=gold"));
    for (address, occasion) in [
        ("?theme=gold&occasion=graduation", "graduation"),
        ("?occasion=funeral", "wedding"),
        ("", "wedding"),
    ] {
        app.get(format!("{CREATE}{address}"))
            .acting_as(&customer)
            .await
            .assert_inertia()
            .equals("occasion", occasion);
    }

    Ok(())
}
