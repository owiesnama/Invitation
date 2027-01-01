use app::models::{Invitation, InvitationStatus, Package, Rsvp, User, Wish, WishStatus};
use app::testing::{at, dashboard};
use laravel::model::update;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan, civil};
use serde_json::json;

async fn owner_of(invitation: &Invitation) -> laravel::Result<User> {
    User::find_or_fail(invitation.user_id).await
}

fn in_tokyo(year: i16, month: i8, day: i8, hour: i8) -> Timestamp {
    civil::date(year, month, day)
        .at(hour, 0, 0, 0)
        .in_tz("Asia/Tokyo")
        .expect("Tokyo is a time zone")
        .timestamp()
}

/// An invitation taking RSVPs, whose wedding is on 10 June 2026 in Tokyo.
async fn on_the_tenth_of_june() -> laravel::Result<Invitation> {
    let mut invitation = Invitation::factory().taking_rsvps().create().await?;
    let mut wedding = app::support::wedding::placeholder();
    wedding.day = civil::date(2026, 6, 10);
    wedding.time_zone = "Asia/Tokyo".to_string();
    invitation.save_wedding(&wedding).await?;

    Ok(invitation)
}

/// Lowers a package's RSVP limit, as the operator might, before an invitation takes it.
async fn with_rsvps(slug: &str, most: u64) -> laravel::Result<()> {
    let mut package = Package::find_by_slug(slug).await?.expect("the package exists");
    let limits = app::models::Limits {
        rsvps: Some(most),
        ..package.limits.clone()
    };
    update!(package { limits }).await?;

    Ok(())
}

#[laravel::test]
async fn the_couple_read_their_answers_newest_change_first_in_pages_of_twenty_five(
    app: Application,
) -> laravel::Result<()> {
    let invitation = Invitation::factory().taking_rsvps().create().await?;
    let owner = owner_of(&invitation).await?;
    let answers = Rsvp::factory()
        .for_(Rsvp::invitation, &invitation)
        .count(30)
        .create()
        .await?;
    let newest = answers.iter().map(|rsvp| rsvp.id).max().expect("there are answers");

    app.get(dashboard(&invitation, "/rsvps"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Dashboard/Rsvps")
        .has_count("rsvps.data", 25)
        .equals("rsvps.total", 30)
        .equals("rsvps.last_page", 2)
        .equals("rsvps.data.0.id", newest)
        .missing("rsvps.data.0.invitation_id")
        .equals("statistics.answers", 30);

    app.get(dashboard(&invitation, "/rsvps?page=2"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("rsvps.data", 5)
        .equals("rsvps.current_page", 2);

    // A changed answer comes first.
    let mut oldest = Rsvp::find_or_fail(answers[0].id).await?;
    app.travel(1.minutes());
    update!(oldest { name: "Changed" }).await?;
    app.get(dashboard(&invitation, "/rsvps"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("rsvps.data.0.name", "Changed");

    Ok(())
}

#[laravel::test]
async fn statistics_count_answers_the_people_coming_and_declines(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .with_package("basic")
        .taking_rsvps()
        .create()
        .await?;
    for guests in [3, 2] {
        Rsvp::factory()
            .for_(Rsvp::invitation, &invitation)
            .state(move |rsvp, _| rsvp.guests(guests))
            .create()
            .await?;
    }
    Rsvp::factory()
        .for_(Rsvp::invitation, &invitation)
        .declined()
        .create()
        .await?;

    app.get(dashboard(&invitation, "/rsvps"))
        .acting_as(&owner_of(&invitation).await?)
        .await
        .assert_inertia()
        .scope("statistics", |statistics| {
            statistics
                .equals("answers", 3)
                .equals("attending", 2)
                .equals("people", 5)
                .equals("declined", 1)
                .equals("limit", 150)
                .equals("full", false)
                .equals("near_limit", false)
        });

    Ok(())
}

#[laravel::test]
async fn with_no_answers_the_page_counts_nothing(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;

    app.get(dashboard(&invitation, "/rsvps"))
        .acting_as(&owner_of(&invitation).await?)
        .await
        .assert_inertia()
        .has_count("rsvps.data", 0)
        .equals("takes_rsvps", false)
        .equals("rsvps_open", false)
        .scope("statistics", |statistics| {
            statistics
                .equals("answers", 0)
                .equals("attending", 0)
                .equals("people", 0)
                .equals("declined", 0)
                .equals("limit", json!(null))
                .equals("full", false)
                .equals("near_limit", false)
        });

    Ok(())
}

#[laravel::test]
async fn the_page_says_when_answers_close_and_that_they_have(app: Application) -> laravel::Result<()> {
    let invitation = on_the_tenth_of_june().await?;
    let owner = owner_of(&invitation).await?;
    let closes = in_tokyo(2026, 6, 11, 0);

    app.travel_to(in_tokyo(2026, 6, 10, 20));
    app.get(dashboard(&invitation, "/rsvps"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("takes_rsvps", true)
        .equals("rsvps_open", true)
        .equals("closes_at", json!(closes))
        .equals("time_zone", "Asia/Tokyo");

    app.travel_to(in_tokyo(2026, 6, 11, 1));
    app.get(dashboard(&invitation, "/rsvps"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("takes_rsvps", true)
        .equals("rsvps_open", false);

    Ok(())
}

#[laravel::test]
async fn the_page_and_deleting_work_in_every_state(app: Application) -> laravel::Result<()> {
    let mut expired = Invitation::factory().taking_rsvps().create().await?;
    update!(expired {
        expires_at: Some(laravel::now().timestamp())
    })
    .await?;
    let mut invitations = vec![expired];
    for status in [
        InvitationStatus::Draft,
        InvitationStatus::Published,
        InvitationStatus::Unpublished,
        InvitationStatus::Archived,
    ] {
        invitations.push(
            Invitation::factory()
                .state(move |invitation, _| invitation.status(status))
                .create()
                .await?,
        );
    }

    for invitation in &invitations {
        let owner = owner_of(invitation).await?;
        let rsvp = Rsvp::factory().for_(Rsvp::invitation, invitation).create().await?;

        app.get(dashboard(invitation, "/rsvps"))
            .acting_as(&owner)
            .await
            .assert_inertia()
            .component("Dashboard/Rsvps")
            .equals("statistics.answers", 1);
        app.delete(dashboard(invitation, &format!("/rsvps/{}", rsvp.id)))
            .acting_as(&owner)
            .from(&dashboard(invitation, "/rsvps"))
            .follow_redirects()
            .await
            .assert_inertia()
            .flash("rsvp", "deleted")
            .equals("statistics.answers", 0);
        assert!(Rsvp::find(rsvp.id).await?.is_none());
    }

    Ok(())
}

#[laravel::test]
async fn guests_cannot_reach_the_couples_answers(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().taking_rsvps().create().await?;
    let rsvp = Rsvp::factory().for_(Rsvp::invitation, &invitation).create().await?;
    let one = format!("/rsvps/{}", rsvp.id);

    app.get(dashboard(&invitation, "/rsvps"))
        .await
        .assert_redirect_to("/login");
    app.delete(dashboard(&invitation, &one))
        .await
        .assert_redirect_to("/login");
    // At the invitation's host, `/rsvps` only takes a guest's own answer.
    app.get(at(&invitation, "/rsvps")).await.assert_status(405);
    app.get(at(&invitation, &dashboard(&invitation, "/rsvps")))
        .await
        .assert_not_found();
    app.delete(at(&invitation, &one)).await.assert_not_found();
    assert!(Rsvp::find(rsvp.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn the_invitations_page_sums_wishes_and_answers(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = owner_of(&invitation).await?;
    Wish::factory().for_(Wish::invitation, &invitation).create().await?;
    Wish::factory()
        .for_(Wish::invitation, &invitation)
        .approved()
        .with_photo("wishes/photo.png")
        .create()
        .await?;

    // An invitation that never took RSVPs shows none of their numbers.
    app.get(dashboard(&invitation, "/overview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("counts.all", 2)
        .equals("counts.pending", 1)
        .equals("counts.with_media", 1)
        .equals("rsvps", json!(null));

    let mut invitation = Invitation::find_or_fail(invitation.id).await?;
    invitation.take_rsvps(true).await?;
    app.get(dashboard(&invitation, "/overview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("rsvps.answers", 0)
        .equals("rsvps.people", 0);

    Rsvp::factory()
        .for_(Rsvp::invitation, &invitation)
        .state(|rsvp, _| rsvp.guests(4))
        .create()
        .await?;
    // Answers given stay counted once the couple turn RSVPs off.
    invitation.take_rsvps(false).await?;
    app.get(dashboard(&invitation, "/overview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("rsvps.answers", 1)
        .equals("rsvps.people", 4)
        .equals("rsvps.limit", json!(null));

    Ok(())
}

#[laravel::test]
async fn both_lists_write_times_in_the_weddings_time_zone(app: Application) -> laravel::Result<()> {
    let mut invitation = on_the_tenth_of_june().await?;
    let owner = owner_of(&invitation).await?;

    for page in ["/wishes", "/overview", "/package", "/rsvps"] {
        app.get(dashboard(&invitation, page))
            .acting_as(&owner)
            .await
            .assert_inertia()
            .equals("time_zone", "Asia/Tokyo");
    }

    // One that no longer reads falls back to UTC rather than failing the page.
    let mut wedding = invitation.wedding();
    wedding.time_zone = "Mars/Olympus".to_string();
    invitation.save_wedding(&wedding).await?;
    for page in ["/wishes", "/overview", "/package", "/rsvps"] {
        app.get(dashboard(&invitation, page))
            .acting_as(&owner)
            .await
            .assert_inertia()
            .equals("time_zone", "UTC");
    }

    Ok(())
}

#[laravel::test]
async fn deleting_the_only_answer_on_the_last_page_lands_on_the_one_before(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().taking_rsvps().create().await?;
    let owner = owner_of(&invitation).await?;
    let answers = Rsvp::factory()
        .for_(Rsvp::invitation, &invitation)
        .count(26)
        .create()
        .await?;
    let oldest = answers.iter().map(|rsvp| rsvp.id).min().expect("there are answers");

    app.delete(dashboard(&invitation, &format!("/rsvps/{oldest}")))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/rsvps?page=2"))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("rsvp", "deleted")
        .equals("rsvps.current_page", 1)
        .has_count("rsvps.data", 25);

    Ok(())
}

#[laravel::test]
async fn a_page_past_the_last_redirects_to_the_last_keeping_the_query(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().taking_rsvps().create().await?;
    let owner = owner_of(&invitation).await?;
    Rsvp::factory()
        .for_(Rsvp::invitation, &invitation)
        .count(26)
        .create()
        .await?;

    let response = app
        .get(dashboard(&invitation, "/rsvps?page=99&from=share"))
        .acting_as(&owner)
        .await;
    response.assert_redirect();
    let location = response.header("location").expect("it redirects");
    assert!(location.contains("page=2"), "{location}");
    assert!(location.contains("from=share"), "{location}");

    app.get(dashboard(&invitation, "/rsvps?page=99"))
        .acting_as(&owner)
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("rsvps.current_page", 2)
        .has_count("rsvps.data", 1);

    // With no answers there is only the empty page to show.
    let empty = Invitation::factory().create().await?;
    app.get(dashboard(&empty, "/rsvps?page=99"))
        .acting_as(&owner_of(&empty).await?)
        .await
        .assert_inertia()
        .has_count("rsvps.data", 0);

    Ok(())
}

#[laravel::test]
async fn there_is_no_closing_day_before_the_couple_apply_their_details(app: Application) -> laravel::Result<()> {
    let mut invitation = Invitation::factory()
        .state(|invitation, _| invitation.status(InvitationStatus::Draft))
        .taking_rsvps()
        .create()
        .await?;
    update!(invitation { details: None }).await?;

    app.get(dashboard(&invitation, "/rsvps"))
        .acting_as(&owner_of(&invitation).await?)
        .await
        .assert_inertia()
        .equals("rsvps_open", true)
        .equals("closes_at", json!(null));

    Ok(())
}

#[laravel::test]
async fn there_is_no_closing_day_when_the_time_zone_does_not_read(app: Application) -> laravel::Result<()> {
    let mut invitation = on_the_tenth_of_june().await?;
    let mut wedding = invitation.wedding();
    wedding.time_zone = "Mars/Olympus".to_string();
    invitation.save_wedding(&wedding).await?;

    app.get(dashboard(&invitation, "/rsvps"))
        .acting_as(&owner_of(&invitation).await?)
        .await
        .assert_inertia()
        .equals("closes_at", json!(null));

    Ok(())
}

#[laravel::test]
async fn turning_answers_on_before_publishing_says_guests_see_the_form_once_published(
    app: Application,
) -> laravel::Result<()> {
    for (status, reaches_guests, flash) in [
        (InvitationStatus::Draft, false, "on_once_published"),
        (InvitationStatus::Unpublished, false, "on_once_published"),
        (InvitationStatus::Archived, false, "on_once_published"),
        (InvitationStatus::Published, true, "on"),
    ] {
        let invitation = Invitation::factory()
            .state(move |invitation, _| invitation.status(status))
            .create()
            .await?;

        app.patch(dashboard(&invitation, "/rsvp-settings"))
            .acting_as(&owner_of(&invitation).await?)
            .from(&dashboard(&invitation, "/rsvps"))
            .form([("takes_rsvps", "true")])
            .follow_redirects()
            .await
            .assert_inertia()
            .flash("rsvps", flash)
            .equals("reaches_guests", reaches_guests);
    }

    let mut expired = Invitation::factory().create().await?;
    update!(expired {
        expires_at: Some(laravel::now().timestamp())
    })
    .await?;
    app.patch(dashboard(&expired, "/rsvp-settings"))
        .acting_as(&owner_of(&expired).await?)
        .from(&dashboard(&expired, "/rsvps"))
        .form([("takes_rsvps", "true")])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("rsvps", "on_once_published")
        .equals("reaches_guests", false);

    Ok(())
}

#[laravel::test]
async fn the_couple_are_warned_at_ninety_percent_of_their_limit_and_when_full(app: Application) -> laravel::Result<()> {
    with_rsvps("basic", 10).await?;
    let invitation = Invitation::factory()
        .with_package("basic")
        .taking_rsvps()
        .create()
        .await?;
    let owner = owner_of(&invitation).await?;

    let mut answers = 0;
    for (reached, near_limit, full) in [(8, false, false), (9, true, false), (10, false, true)] {
        Rsvp::factory()
            .for_(Rsvp::invitation, &invitation)
            .count(reached - answers)
            .create()
            .await?;
        answers = reached;

        app.get(dashboard(&invitation, "/rsvps"))
            .acting_as(&owner)
            .await
            .assert_inertia()
            .scope("statistics", |statistics| {
                statistics
                    .equals("answers", reached)
                    .equals("limit", 10)
                    .equals("near_limit", near_limit)
                    .equals("full", full)
                    .etc()
            });
    }

    Ok(())
}

#[laravel::test]
async fn an_administrator_cannot_read_or_delete_a_couples_answers(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().taking_rsvps().create().await?;
    let rsvp = Rsvp::factory().for_(Rsvp::invitation, &invitation).create().await?;
    let admin = User::factory().admin().create().await?;

    app.get(dashboard(&invitation, "/rsvps"))
        .acting_as(&admin)
        .await
        .assert_status(403);
    app.delete(dashboard(&invitation, &format!("/rsvps/{}", rsvp.id)))
        .acting_as(&admin)
        .await
        .assert_status(403);
    assert!(Rsvp::find(rsvp.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn the_strip_shows_the_packages_limit(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .with_package("basic")
        .taking_rsvps()
        .create()
        .await?;

    app.get(dashboard(&invitation, "/overview"))
        .acting_as(&owner_of(&invitation).await?)
        .await
        .assert_inertia()
        .equals("rsvps.answers", 0)
        .equals("rsvps.limit", 150)
        .equals("rsvps.full", false);

    Ok(())
}

async fn wish(invitation: &Invitation, name: &'static str, message: &'static str) -> laravel::Result<Wish> {
    Wish::factory()
        .for_(Wish::invitation, invitation)
        .state(move |wish, _| wish.name(name).message(message))
        .create()
        .await
}

fn messages(response: &laravel::testing::TestResponse) -> Vec<String> {
    let page = response.assert_inertia();
    let mut messages: Vec<String> = page
        .prop("wishes.data")
        .and_then(|wishes| wishes.as_array())
        .expect("the wishes are listed")
        .iter()
        .map(|wish| wish["message"].as_str().unwrap_or_default().to_string())
        .collect();
    messages.sort();

    messages
}

#[laravel::test]
async fn the_couple_search_wishes_by_name_and_message(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = owner_of(&invitation).await?;
    wish(&invitation, "Khalid", "Mabrouk!").await?;
    wish(&invitation, "Sara", "With love from Khalid's family").await?;
    wish(&invitation, "Mona", "100% happy for you").await?;
    wish(&invitation, "Omar", "100 times congratulations").await?;
    wish(&invitation, "Laila", "under_score").await?;
    wish(&invitation, "Hana", r"back\slash").await?;
    wish(&invitation, "أحمد", "ألف مبروك").await?;

    for (q, found) in [
        ("khalid", vec!["Mabrouk!", "With love from Khalid's family"]),
        ("  Mabrouk  ", vec!["Mabrouk!"]),
        // `%` and `_` are the letters typed, not patterns.
        ("100%", vec!["100% happy for you"]),
        ("_", vec!["under_score"]),
        ("\\", vec![r"back\slash"]),
        ("k\\s", vec![r"back\slash"]),
        ("أحمد", vec!["ألف مبروك"]),
        // Arabic letter forms aren't folded.
        ("احمد", vec![]),
    ] {
        let response = app
            .get(dashboard(&invitation, &format!("/wishes?q={}", urlencoding(q))))
            .acting_as(&owner)
            .await;
        assert_eq!(messages(&response), found, "searching {q:?}");
        // The tabs count the whole invitation, whatever the search.
        response
            .assert_inertia()
            .equals("q", q.trim())
            .equals("counts.all", 7)
            .equals("wishes.total", found.len());
    }

    Ok(())
}

fn urlencoding(q: &str) -> String {
    q.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => (byte as char).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

#[laravel::test]
async fn private_wishes_stay_out_of_the_status_tabs_also_when_searching(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = owner_of(&invitation).await?;
    wish(&invitation, "Khalid", "Mabrouk, public").await?;
    for status in [WishStatus::Pending, WishStatus::Approved, WishStatus::Rejected] {
        Wish::factory()
            .for_(Wish::invitation, &invitation)
            .with_private_message()
            .state(move |wish, _| wish.message("Mabrouk, private").status(status))
            .create()
            .await?;
    }

    for (filters, found) in [
        (
            "?q=Mabrouk",
            vec![
                "Mabrouk, private",
                "Mabrouk, private",
                "Mabrouk, private",
                "Mabrouk, public",
            ],
        ),
        (
            "?private=true&q=Mabrouk",
            vec!["Mabrouk, private", "Mabrouk, private", "Mabrouk, private"],
        ),
        ("?status=pending&q=Mabrouk", vec!["Mabrouk, public"]),
        ("?status=approved&q=Mabrouk", vec![]),
        ("?status=rejected&q=private", vec![]),
        ("?status=pending&q=private", vec![]),
        // The private tab wins over a status sent with it.
        (
            "?private=true&status=pending",
            vec!["Mabrouk, private", "Mabrouk, private", "Mabrouk, private"],
        ),
    ] {
        let response = app
            .get(dashboard(&invitation, &format!("/wishes{filters}")))
            .acting_as(&owner)
            .await;
        assert_eq!(messages(&response), found, "{filters}");
    }

    Ok(())
}

#[laravel::test]
async fn wishes_come_in_pages_of_twenty_that_keep_their_filters(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = owner_of(&invitation).await?;
    Wish::factory()
        .for_(Wish::invitation, &invitation)
        .state(|wish, _| wish.message("Mabrouk"))
        .count(45)
        .create()
        .await?;
    Wish::factory()
        .for_(Wish::invitation, &invitation)
        .approved()
        .count(3)
        .create()
        .await?;

    app.get(dashboard(&invitation, "/wishes"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("wishes.data", 20)
        .equals("wishes.total", 48)
        .equals("wishes.last_page", 3);

    let response = app
        .get(dashboard(&invitation, "/wishes?status=pending&q=Mabrouk&page=2"))
        .acting_as(&owner)
        .await;
    response
        .assert_inertia()
        .has_count("wishes.data", 20)
        .equals("wishes.current_page", 2)
        .equals("wishes.total", 45)
        .equals("status", "pending")
        .equals("q", "Mabrouk");
    let page = response.assert_inertia();
    for link in ["next_page_url", "prev_page_url"] {
        let url = page
            .prop(&format!("wishes.{link}"))
            .and_then(|url| url.as_str())
            .expect("there is one");
        assert!(url.contains("status=pending") && url.contains("q=Mabrouk"), "{url}");
    }

    // Past the last page is the last page, keeping the filters.
    let response = app
        .get(dashboard(&invitation, "/wishes?status=pending&q=Mabrouk&page=9"))
        .acting_as(&owner)
        .await;
    response.assert_redirect();
    let location = response.header("location").expect("it redirects");
    assert!(
        location.contains("page=3") && location.contains("status=pending") && location.contains("q=Mabrouk"),
        "{location}"
    );

    Ok(())
}

#[laravel::test]
async fn the_couple_filter_wishes_with_an_attachment(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = owner_of(&invitation).await?;
    wish(&invitation, "Khalid", "Words only").await?;
    for (message, approved) in [("A photo", false), ("An approved photo", true)] {
        Wish::factory()
            .for_(Wish::invitation, &invitation)
            .with_photo("wishes/photo.png")
            .state(move |wish, _| {
                wish.message(message).status(if approved {
                    WishStatus::Approved
                } else {
                    WishStatus::Pending
                })
            })
            .create()
            .await?;
    }

    let response = app
        .get(dashboard(&invitation, "/wishes?with_media=true"))
        .acting_as(&owner)
        .await;
    assert_eq!(messages(&response), ["A photo", "An approved photo"]);
    response
        .assert_inertia()
        .equals("with_media", true)
        .equals("counts.with_media", 2);
    let response = app
        .get(dashboard(&invitation, "/wishes?with_media=true&status=approved"))
        .acting_as(&owner)
        .await;
    assert_eq!(messages(&response), ["An approved photo"]);

    Ok(())
}

#[laravel::test]
async fn filters_that_do_not_read_show_the_whole_list(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().taking_rsvps().create().await?;
    let owner = owner_of(&invitation).await?;
    wish(&invitation, "Khalid", "Mabrouk").await?;
    Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_private_message()
        .create()
        .await?;
    Rsvp::factory().for_(Rsvp::invitation, &invitation).create().await?;
    Rsvp::factory()
        .for_(Rsvp::invitation, &invitation)
        .declined()
        .create()
        .await?;
    let too_long = "k".repeat(101);

    for filters in [
        "?status=deleted".to_string(),
        "?private=maybe".to_string(),
        "?with_media=sometimes".to_string(),
        format!("?q={too_long}"),
        "?q=".to_string(),
        "?page=abc".to_string(),
    ] {
        app.get(dashboard(&invitation, &format!("/wishes{filters}")))
            .acting_as(&owner)
            .await
            .assert_inertia()
            .has_count("wishes.data", 2)
            .equals("q", "");
    }
    for filters in ["?attending=perhaps".to_string(), format!("?q={too_long}")] {
        app.get(dashboard(&invitation, &format!("/rsvps{filters}")))
            .acting_as(&owner)
            .await
            .assert_inertia()
            .has_count("rsvps.data", 2)
            .equals("attending", json!(null))
            .equals("q", "");
    }

    Ok(())
}

#[laravel::test]
async fn moderating_from_a_filtered_page_returns_to_it(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = owner_of(&invitation).await?;
    Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_photo("wishes/photo.png")
        .state(|wish, _| wish.message("Mabrouk"))
        .count(22)
        .create()
        .await?;
    let wishes = invitation.wishes().order_by(Wish::id).get().await?;
    let view = dashboard(&invitation, "/wishes?status=pending&q=Mabrouk&page=2");

    app.patch(dashboard(&invitation, &format!("/wishes/{}", wishes[0].id)))
        .acting_as(&owner)
        .from(&view)
        .form([("status", "approved")])
        .await
        .assert_redirect_to(&view);
    app.patch(dashboard(&invitation, &format!("/wishes/{}/media", wishes[1].id)))
        .acting_as(&owner)
        .from(&view)
        .form([("status", "approved")])
        .await
        .assert_redirect_to(&view);
    app.delete(dashboard(&invitation, &format!("/wishes/{}", wishes[2].id)))
        .acting_as(&owner)
        .from(&view)
        .await
        .assert_redirect_to(&view);

    // The approved wish left the tab and the deleted one the invitation, so the tab fits on page 1 again.
    app.get(view.clone())
        .acting_as(&owner)
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("wishes.current_page", 1)
        .has_count("wishes.data", 20);

    Ok(())
}

#[laravel::test]
async fn the_couple_filter_answers_and_search_names_and_notes(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().taking_rsvps().create().await?;
    let owner = owner_of(&invitation).await?;
    Rsvp::factory()
        .for_(Rsvp::invitation, &invitation)
        .state(|rsvp, _| rsvp.name("Khalid"))
        .count(27)
        .create()
        .await?;
    Rsvp::factory()
        .for_(Rsvp::invitation, &invitation)
        .state(|rsvp, _| rsvp.name("Sara").note(Some("Khalid's sister".to_string())))
        .create()
        .await?;
    Rsvp::factory()
        .for_(Rsvp::invitation, &invitation)
        .declined()
        .state(|rsvp, _| rsvp.name("Mona").note(Some("Travelling, sorry".to_string())))
        .create()
        .await?;

    for (filters, total) in [
        ("?attending=true", 28),
        ("?attending=false", 1),
        ("?q=khalid", 28),
        ("?q=sister", 1),
        ("?attending=false&q=khalid", 0),
        ("?attending=false&q=travelling", 1),
    ] {
        app.get(dashboard(&invitation, &format!("/rsvps{filters}")))
            .acting_as(&owner)
            .await
            .assert_inertia()
            .equals("rsvps.total", total)
            // The numbers are the invitation's, whatever the filter.
            .equals("statistics.answers", 29);
    }

    let response = app
        .get(dashboard(&invitation, "/rsvps?attending=true&q=khalid&page=2"))
        .acting_as(&owner)
        .await;
    let page = response.assert_inertia();
    page.has_count("rsvps.data", 3)
        .equals("attending", true)
        .equals("q", "khalid");
    let previous = page
        .prop("rsvps.prev_page_url")
        .and_then(|url| url.as_str())
        .expect("there is one");
    assert!(
        previous.contains("attending=true") && previous.contains("q=khalid"),
        "{previous}"
    );

    Ok(())
}

#[laravel::test]
async fn deleting_the_last_answer_on_a_filtered_page_keeps_the_filter(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().taking_rsvps().create().await?;
    let owner = owner_of(&invitation).await?;
    let coming = Rsvp::factory()
        .for_(Rsvp::invitation, &invitation)
        .count(26)
        .create()
        .await?;
    Rsvp::factory()
        .for_(Rsvp::invitation, &invitation)
        .declined()
        .count(5)
        .create()
        .await?;
    let oldest = coming.iter().map(|rsvp| rsvp.id).min().expect("there are answers");
    let view = dashboard(&invitation, "/rsvps?attending=true&page=2");

    let response = app
        .delete(dashboard(&invitation, &format!("/rsvps/{oldest}")))
        .acting_as(&owner)
        .from(&view)
        .await;
    response.assert_redirect_to(&view);
    let response = app.get(view.clone()).acting_as(&owner).await;
    let location = response.header("location").expect("page 2 is past the last");
    assert!(
        location.contains("attending=true") && location.contains("page=1"),
        "{location}"
    );

    app.get(view)
        .acting_as(&owner)
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("attending", true)
        .equals("rsvps.current_page", 1)
        .has_count("rsvps.data", 25);

    Ok(())
}
