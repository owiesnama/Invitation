use app::models::{Entitlement, Invitation, InvitationStatus, Package, Rsvp, User, Wish};
use app::testing::{at, dashboard, guest_session, rsvp_session};
use laravel::model::update;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, civil};
use serde_json::json;

const COMING_WITH_THREE: [(&str, &str); 4] = [
    ("name", "Khalid"),
    ("attending", "true"),
    ("guests", "3"),
    ("note", "We'll be there after dinner"),
];
const NOT_COMING: [(&str, &str); 2] = [("name", "Khalid"), ("attending", "false")];

async fn owner_of(invitation: &Invitation) -> laravel::Result<User> {
    User::find_or_fail(invitation.user_id).await
}

/// A wall clock in Tokyo, nine hours ahead of UTC, so a check made in UTC would be off by a day.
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

async fn answer(app: &Application, invitation: &Invitation, form: &[(&str, &str)]) -> TestResponse {
    app.post(at(invitation, "/rsvps"))
        .from(&at(invitation, "/"))
        .form(form.to_vec())
        .follow_redirects()
        .await
}

async fn change(app: &Application, invitation: &Invitation, rsvp: &Rsvp, form: &[(&str, &str)]) -> TestResponse {
    app.patch(at(invitation, "/rsvps/mine"))
        .from(&at(invitation, "/"))
        .with_session(rsvp_session(invitation, rsvp.id))
        .form(form.to_vec())
        .follow_redirects()
        .await
}

/// Lowers a package's RSVP limit, as the operator might.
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
async fn a_guest_says_they_will_come_and_how_many_they_will_be(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().taking_rsvps().create().await?;

    answer(&app, &invitation, &COMING_WITH_THREE)
        .await
        .assert_inertia()
        .flash("rsvp", "sent")
        .missing_flash("wish")
        .equals("rsvps_open", true)
        .scope("own_rsvp", |own| {
            own.equals("name", "Khalid")
                .equals("attending", true)
                .equals("guests", 3)
                .equals("note", "We'll be there after dinner")
        });

    let rsvp = invitation.rsvps().first().await?.expect("the answer is stored");
    assert_eq!((rsvp.name.as_str(), rsvp.attending, rsvp.guests), ("Khalid", true, 3));
    assert_eq!(rsvp.note.as_deref(), Some("We'll be there after dinner"));

    Ok(())
}

#[laravel::test]
async fn a_guest_who_cannot_come_brings_nobody(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().taking_rsvps().create().await?;

    answer(
        &app,
        &invitation,
        &[("name", "Huda"), ("attending", "false"), ("guests", "4")],
    )
    .await
    .assert_inertia()
    .flash("rsvp", "sent")
    .equals("own_rsvp.attending", false)
    .equals("own_rsvp.guests", 0)
    .equals("own_rsvp.note", json!(null));

    let rsvp = invitation.rsvps().first().await?.expect("the answer is stored");
    assert_eq!((rsvp.attending, rsvp.guests), (false, 0));

    Ok(())
}

#[laravel::test]
async fn an_answer_needs_a_name_and_a_number_for_those_coming(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().taking_rsvps().create().await?;
    let note = "a".repeat(301);

    for (form, field) in [
        (vec![("name", "Khalid"), ("attending", "true")], "guests"),
        (vec![("attending", "true"), ("guests", "2")], "name"),
        (vec![("name", "Khalid"), ("guests", "2")], "attending"),
        (
            vec![("name", "Khalid"), ("attending", "true"), ("guests", "0")],
            "guests",
        ),
        (
            vec![("name", "Khalid"), ("attending", "true"), ("guests", "11")],
            "guests",
        ),
        (
            vec![
                ("name", "Khalid"),
                ("attending", "true"),
                ("guests", "2"),
                ("note", note.as_str()),
            ],
            "note",
        ),
    ] {
        app.post(at(&invitation, "/rsvps"))
            .from(&at(&invitation, "/"))
            .form(form)
            .await
            .assert_redirect_back_with_errors(&[field]);
    }
    assert_eq!(invitation.rsvps().count().await?, 0);

    answer(
        &app,
        &invitation,
        &[("name", "Khalid"), ("attending", "true"), ("guests", "10")],
    )
    .await
    .assert_inertia()
    .flash("rsvp", "sent");

    Ok(())
}

#[laravel::test]
async fn a_guest_answers_once_from_a_browser(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().taking_rsvps().create().await?;
    let rsvp = Rsvp::factory().for_(Rsvp::invitation, &invitation).create().await?;

    app.post(at(&invitation, "/rsvps"))
        .from(&at(&invitation, "/"))
        .with_session(rsvp_session(&invitation, rsvp.id))
        .form(COMING_WITH_THREE)
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.rsvp", "already_sent")
        .missing("errors.wish")
        .missing_flash("rsvp");
    assert_eq!(invitation.rsvps().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_guest_changes_their_answer_and_back(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().taking_rsvps().create().await?;
    let rsvp = Rsvp::factory().for_(Rsvp::invitation, &invitation).create().await?;

    change(
        &app,
        &invitation,
        &rsvp,
        &[("name", "Khalid"), ("attending", "false"), ("guests", "3")],
    )
    .await
    .assert_inertia()
    .flash("rsvp", "updated")
    .missing_flash("wish")
    .equals("own_rsvp.attending", false)
    .equals("own_rsvp.guests", 0);
    let declined = Rsvp::find_or_fail(rsvp.id).await?;
    assert_eq!(
        (declined.name.as_str(), declined.attending, declined.guests),
        ("Khalid", false, 0)
    );

    change(&app, &invitation, &rsvp, &COMING_WITH_THREE)
        .await
        .assert_inertia()
        .flash("rsvp", "updated")
        .equals("own_rsvp.attending", true)
        .equals("own_rsvp.guests", 3);
    let coming = Rsvp::find_or_fail(rsvp.id).await?;
    assert_eq!((coming.attending, coming.guests), (true, 3));
    assert_eq!(coming.note.as_deref(), Some("We'll be there after dinner"));
    assert_eq!(invitation.rsvps().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_guest_without_an_answer_has_nothing_to_change(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().taking_rsvps().create().await?;

    app.patch(at(&invitation, "/rsvps/mine"))
        .from(&at(&invitation, "/"))
        .form(COMING_WITH_THREE)
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.rsvp", "not_editable")
        .missing("errors.wish");
    assert_eq!(invitation.rsvps().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_guest_whose_answer_the_couple_deleted_answers_anew(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().taking_rsvps().create().await?;
    let rsvp = Rsvp::factory().for_(Rsvp::invitation, &invitation).create().await?;
    app.delete(dashboard(&invitation, &format!("/rsvps/{}", rsvp.id)))
        .acting_as(&owner_of(&invitation).await?)
        .await
        .assert_redirect();
    assert!(Rsvp::find(rsvp.id).await?.is_none());

    change(&app, &invitation, &rsvp, &COMING_WITH_THREE)
        .await
        .assert_inertia()
        .equals("errors.rsvp", "not_editable");

    app.post(at(&invitation, "/rsvps"))
        .from(&at(&invitation, "/"))
        .with_session(rsvp_session(&invitation, rsvp.id))
        .form(COMING_WITH_THREE)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("rsvp", "sent")
        .equals("own_rsvp.guests", 3);
    assert_eq!(invitation.rsvps().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn wishes_and_rsvps_keep_their_messages_apart(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let wish = Wish::factory().for_(Wish::invitation, &invitation).create().await?;

    // RSVPs are off here, so an answer is refused, and only the RSVP form hears of it.
    answer(&app, &invitation, &COMING_WITH_THREE)
        .await
        .assert_inertia()
        .equals("errors.rsvp", "closed")
        .missing("errors.wish")
        .missing_flash("wish");

    app.post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .with_session(guest_session(&invitation, wish.id))
        .form([("name", "Khalid"), ("message", "Again")])
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.wish", "already_sent")
        .missing("errors.rsvp");

    app.post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .form([("name", "Khalid"), ("message", "Mabrouk!")])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("wish", "sent")
        .missing_flash("rsvp")
        .equals("own_rsvp", json!(null));

    Ok(())
}

#[laravel::test]
async fn rsvps_are_off_until_the_couple_turn_them_on(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = owner_of(&invitation).await?;
    assert!(!invitation.takes_rsvps);

    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("rsvps_open", false)
        .equals("own_rsvp", json!(null));
    answer(&app, &invitation, &COMING_WITH_THREE)
        .await
        .assert_inertia()
        .equals("errors.rsvp", "closed");

    app.patch(dashboard(&invitation, "/rsvp-settings"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/rsvps"))
        .form([("takes_rsvps", "true")])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("rsvps", "on");
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("rsvps_open", true);
    answer(&app, &invitation, &COMING_WITH_THREE)
        .await
        .assert_inertia()
        .flash("rsvp", "sent");
    let rsvp = invitation.rsvps().first().await?.expect("the answer is stored");

    // Turned off again, they close at once; the answers stay with the couple.
    app.patch(dashboard(&invitation, "/rsvp-settings"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/rsvps"))
        .form([("takes_rsvps", "false")])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("rsvps", "off");
    app.get(at(&invitation, "/"))
        .with_session(rsvp_session(&invitation, rsvp.id))
        .await
        .assert_inertia()
        .equals("rsvps_open", false)
        .equals("own_rsvp.guests", 3);
    answer(&app, &invitation, &NOT_COMING)
        .await
        .assert_inertia()
        .equals("errors.rsvp", "closed");
    change(&app, &invitation, &rsvp, &NOT_COMING)
        .await
        .assert_inertia()
        .equals("errors.rsvp", "closed");
    assert_eq!(Rsvp::find_or_fail(rsvp.id).await?.guests, 3);
    assert_eq!(invitation.rsvps().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn the_couple_turn_rsvps_on_in_any_state(app: Application) -> laravel::Result<()> {
    for status in [InvitationStatus::Draft, InvitationStatus::Archived] {
        let invitation = Invitation::factory()
            .state(move |invitation, _| invitation.status(status))
            .create()
            .await?;

        app.patch(dashboard(&invitation, "/rsvp-settings"))
            .acting_as(&owner_of(&invitation).await?)
            .from(&dashboard(&invitation, "/rsvps"))
            .form([("takes_rsvps", "true")])
            .await
            .assert_redirect_back_without_errors();

        assert!(Invitation::find_or_fail(invitation.id).await?.takes_rsvps);
    }

    Ok(())
}

#[laravel::test]
async fn the_switch_needs_an_answer(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().taking_rsvps().create().await?;

    app.patch(dashboard(&invitation, "/rsvp-settings"))
        .acting_as(&owner_of(&invitation).await?)
        .from(&dashboard(&invitation, "/rsvps"))
        .await
        .assert_redirect_back_with_errors(&["takes_rsvps"]);
    assert!(Invitation::find_or_fail(invitation.id).await?.takes_rsvps);

    Ok(())
}

#[laravel::test]
async fn rsvps_close_at_the_end_of_the_wedding_day_where_it_takes_place(app: Application) -> laravel::Result<()> {
    let invitation = on_the_tenth_of_june().await?;
    let rsvp = Rsvp::factory().for_(Rsvp::invitation, &invitation).create().await?;

    // The day's last hour in Tokyo, which is still the afternoon in UTC...
    app.travel_to(in_tokyo(2026, 6, 10, 23));
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("rsvps_open", true);
    change(&app, &invitation, &rsvp, &NOT_COMING)
        .await
        .assert_inertia()
        .flash("rsvp", "updated");

    // ...and from midnight in Tokyo they are closed, while it's still the 10th in UTC.
    app.travel_to(in_tokyo(2026, 6, 11, 1));
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("rsvps_open", false);
    answer(&app, &invitation, &COMING_WITH_THREE)
        .await
        .assert_inertia()
        .equals("errors.rsvp", "closed");
    change(&app, &invitation, &rsvp, &COMING_WITH_THREE)
        .await
        .assert_inertia()
        .equals("errors.rsvp", "closed");
    assert!(!Rsvp::find_or_fail(rsvp.id).await?.attending);
    assert_eq!(invitation.rsvps().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn wishes_staying_open_keeps_no_rsvps_open(app: Application) -> laravel::Result<()> {
    let mut invitation = on_the_tenth_of_june().await?;
    update!(invitation { wishes_stay_open: true }).await?;

    app.travel_to(in_tokyo(2026, 6, 11, 1));
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("wishes_open", true)
        .equals("rsvps_open", false);
    answer(&app, &invitation, &COMING_WITH_THREE)
        .await
        .assert_inertia()
        .equals("errors.rsvp", "closed");

    Ok(())
}

#[laravel::test]
async fn a_day_that_no_longer_reads_keeps_rsvps_open(app: Application) -> laravel::Result<()> {
    let mut invitation = Invitation::factory().taking_rsvps().create().await?;
    let mut wedding = app::support::wedding::placeholder();
    wedding.day = civil::date(2026, 6, 10);
    wedding.time_zone = "Mars/Olympus".to_string();
    invitation.save_wedding(&wedding).await?;

    app.travel_to(in_tokyo(2027, 1, 1, 12));
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("rsvps_open", true);
    answer(&app, &invitation, &COMING_WITH_THREE)
        .await
        .assert_inertia()
        .flash("rsvp", "sent");

    Ok(())
}

#[laravel::test]
async fn guests_answer_only_an_invitation_they_can_open(app: Application) -> laravel::Result<()> {
    let mut expired = Invitation::factory().taking_rsvps().create().await?;
    update!(expired {
        expires_at: Some(laravel::now().timestamp())
    })
    .await?;
    let mut invitations = vec![expired];
    for status in [
        InvitationStatus::Draft,
        InvitationStatus::Unpublished,
        InvitationStatus::Archived,
    ] {
        invitations.push(
            Invitation::factory()
                .taking_rsvps()
                .state(move |invitation, _| invitation.status(status))
                .create()
                .await?,
        );
    }

    for invitation in &invitations {
        let rsvp = Rsvp::factory().for_(Rsvp::invitation, invitation).create().await?;

        app.post(at(invitation, "/rsvps"))
            .form(COMING_WITH_THREE)
            .await
            .assert_not_found();
        app.patch(at(invitation, "/rsvps/mine"))
            .with_session(rsvp_session(invitation, rsvp.id))
            .form(NOT_COMING)
            .await
            .assert_not_found();

        assert_eq!(invitation.rsvps().count().await?, 1);
        assert!(Rsvp::find_or_fail(rsvp.id).await?.attending);
    }

    Ok(())
}

#[laravel::test]
async fn new_answers_stop_at_the_packages_limit(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .with_package("basic")
        .taking_rsvps()
        .create()
        .await?;
    let invitation = Invitation::find_or_fail(invitation.id).await?;
    // Every answer counts, coming or not.
    let declined = Rsvp::factory()
        .for_(Rsvp::invitation, &invitation)
        .declined()
        .create()
        .await?;
    Rsvp::factory()
        .for_(Rsvp::invitation, &invitation)
        .count(148)
        .create()
        .await?;
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("rsvps_full", false);

    answer(&app, &invitation, &COMING_WITH_THREE)
        .await
        .assert_inertia()
        .flash("rsvp", "sent")
        .equals("rsvps_full", true);
    assert_eq!(invitation.rsvps().count().await?, 150);

    app.post(at(&invitation, "/rsvps"))
        .from(&at(&invitation, "/"))
        .json(json!({ "name": "Sara", "attending": true, "guests": 2 }))
        .await
        .assert_invalid(&["rsvp"]);
    answer(&app, &invitation, &NOT_COMING)
        .await
        .assert_inertia()
        .equals("errors.rsvp", "full");
    assert_eq!(invitation.rsvps().count().await?, 150);

    // A guest who answered may still change their answer.
    change(&app, &invitation, &declined, &COMING_WITH_THREE)
        .await
        .assert_inertia()
        .flash("rsvp", "updated")
        .equals("rsvps_full", true);
    assert_eq!(Rsvp::find_or_fail(declined.id).await?.guests, 3);

    // An answer the couple delete frees its place.
    app.delete(dashboard(&invitation, &format!("/rsvps/{}", declined.id)))
        .acting_as(&owner_of(&invitation).await?)
        .await
        .assert_redirect();
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("rsvps_full", false);
    answer(&app, &invitation, &NOT_COMING)
        .await
        .assert_inertia()
        .flash("rsvp", "sent");

    Ok(())
}

#[laravel::test]
async fn an_upgrade_opens_a_full_invitation_to_answers_again(app: Application) -> laravel::Result<()> {
    with_rsvps("basic", 2).await?;
    let invitation = Invitation::factory()
        .with_package("basic")
        .taking_rsvps()
        .create()
        .await?;
    let mut invitation = Invitation::find_or_fail(invitation.id).await?;
    Rsvp::factory()
        .for_(Rsvp::invitation, &invitation)
        .count(2)
        .create()
        .await?;
    answer(&app, &invitation, &COMING_WITH_THREE)
        .await
        .assert_inertia()
        .equals("errors.rsvp", "full");

    let standard = Package::find_by_slug("standard").await?.expect("the package exists");
    Entitlement::grant(&mut invitation, &standard, standard.price, "Upgraded by a test")
        .await?
        .expect("an upgrade");

    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("rsvps_full", false);
    answer(&app, &invitation, &COMING_WITH_THREE)
        .await
        .assert_inertia()
        .flash("rsvp", "sent");
    assert_eq!(invitation.rsvps().count().await?, 3);

    Ok(())
}

#[laravel::test]
async fn without_a_limit_answers_never_fill_up(app: Application) -> laravel::Result<()> {
    with_rsvps("basic", 1).await?;
    let premium = Invitation::factory()
        .with_package("premium")
        .taking_rsvps()
        .create()
        .await?;
    let without = Invitation::factory().taking_rsvps().create().await?;
    let complimentary = Invitation::factory().taking_rsvps().create().await?;
    // As the migration gives the wedding the platform began with.
    let id = complimentary.id;
    laravel::db::query!(
        "INSERT INTO entitlements (invitation_id, snapshot, paid, source, note, started_at, created_at, updated_at)
         VALUES ({id}, '{{\"slug\":\"complimentary\",\"name_ar\":\"\",\"name_en\":\"\",\"price\":0,\"limits\":{{\"themes\":null,\"looks\":true,\"music\":true,\"wish_media\":[\"photo\",\"audio\",\"video\"],\"wishes\":null,\"rsvps\":null,\"storage_megabytes\":null,\"days\":null}}}}', 0,
                'complimentary', 'x', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .statement()
    .await?;
    assert!(complimentary.allowance().await?.package().is_some());

    for invitation in [&premium, &without, &complimentary] {
        Rsvp::factory()
            .for_(Rsvp::invitation, invitation)
            .count(3)
            .create()
            .await?;
        answer(&app, invitation, &COMING_WITH_THREE)
            .await
            .assert_inertia()
            .flash("rsvp", "sent")
            .equals("rsvps_full", false);
    }

    Ok(())
}

#[laravel::test]
async fn guests_learn_nothing_of_anyone_elses_answer(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().taking_rsvps().create().await?;
    Rsvp::factory()
        .for_(Rsvp::invitation, &invitation)
        .state(|rsvp, _| {
            rsvp.name("Someone Else Entirely")
                .note(Some("A note for the couple".to_string()))
        })
        .count(3)
        .create()
        .await?;
    let own = Rsvp::factory()
        .for_(Rsvp::invitation, &invitation)
        .state(|rsvp, _| rsvp.name("Khalid"))
        .create()
        .await?;

    for session in [json!({}), rsvp_session(&invitation, own.id)] {
        app.get(at(&invitation, "/"))
            .with_session(session)
            .await
            .assert_dont_see("Someone Else Entirely")
            .assert_dont_see("A note for the couple")
            .assert_inertia()
            .missing("rsvps")
            .missing("rsvp_count")
            .missing("rsvps_count")
            .equals("rsvps_full", false);
    }

    // A guest's own answer holds only what they gave.
    app.get(at(&invitation, "/"))
        .with_session(rsvp_session(&invitation, own.id))
        .await
        .assert_inertia()
        .scope("own_rsvp", |rsvp| {
            rsvp.equals("name", "Khalid")
                .equals("attending", true)
                .equals("guests", 2)
                .equals("note", json!(null))
        });

    Ok(())
}

#[laravel::test]
async fn the_preview_shows_no_guests_answer_and_the_saved_days_rsvps(app: Application) -> laravel::Result<()> {
    let mut invitation = on_the_tenth_of_june().await?;
    let owner = owner_of(&invitation).await?;
    let rsvp = Rsvp::factory().for_(Rsvp::invitation, &invitation).create().await?;
    // A later day only typed in the builder doesn't open them.
    update!(invitation {
        draft: Some(r#"{"day":"2030-01-01"}"#)
    })
    .await?;

    app.travel_to(in_tokyo(2026, 6, 9, 12));
    app.get(dashboard(&invitation, "/preview"))
        .acting_as(&owner)
        .with_session(rsvp_session(&invitation, rsvp.id))
        .await
        .assert_inertia()
        .equals("previewing", true)
        .equals("rsvps_open", true)
        .equals("own_rsvp", json!(null));

    app.travel_to(in_tokyo(2026, 6, 11, 1));
    app.get(dashboard(&invitation, "/preview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("rsvps_open", false)
        .equals("own_rsvp", json!(null));

    Ok(())
}

#[laravel::test]
async fn answering_and_changing_share_six_tries_a_minute(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().taking_rsvps().create().await?;
    let rsvp = Rsvp::factory().for_(Rsvp::invitation, &invitation).create().await?;

    for _ in 0..3 {
        change(&app, &invitation, &rsvp, &NOT_COMING)
            .await
            .assert_inertia()
            .flash("rsvp", "updated");
    }
    for _ in 0..3 {
        answer(&app, &invitation, &NOT_COMING)
            .await
            .assert_inertia()
            .flash("rsvp", "sent");
    }

    answer(&app, &invitation, &COMING_WITH_THREE)
        .await
        .assert_inertia()
        .equals("errors.rsvp", "throttled")
        .missing("errors.wish");
    change(&app, &invitation, &rsvp, &COMING_WITH_THREE)
        .await
        .assert_inertia()
        .equals("errors.rsvp", "throttled");
    assert_eq!(invitation.rsvps().count().await?, 4);
    assert!(!Rsvp::find_or_fail(rsvp.id).await?.attending);

    Ok(())
}

#[laravel::test]
async fn a_decline_lets_through_whatever_count_its_form_still_holds(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().taking_rsvps().create().await?;

    answer(
        &app,
        &invitation,
        &[("name", "Huda"), ("attending", "false"), ("guests", "0")],
    )
    .await
    .assert_inertia()
    .flash("rsvp", "sent")
    .equals("own_rsvp.guests", 0);
    let rsvp = invitation.rsvps().first().await?.expect("the answer is stored");

    for count in ["0", "11"] {
        change(
            &app,
            &invitation,
            &rsvp,
            &[("name", "Huda"), ("attending", "false"), ("guests", count)],
        )
        .await
        .assert_inertia()
        .flash("rsvp", "updated");
        assert_eq!(Rsvp::find_or_fail(rsvp.id).await?.guests, 0);
    }

    Ok(())
}

#[laravel::test]
async fn a_change_needs_a_name_and_a_number_for_those_coming(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().taking_rsvps().create().await?;
    let rsvp = Rsvp::factory().for_(Rsvp::invitation, &invitation).create().await?;
    let session = rsvp_session(&invitation, rsvp.id);

    for (form, field) in [
        (
            vec![("name", "Khalid"), ("attending", "true"), ("guests", "0")],
            "guests",
        ),
        (
            vec![("name", "Khalid"), ("attending", "true"), ("guests", "11")],
            "guests",
        ),
        (vec![("attending", "true"), ("guests", "2")], "name"),
    ] {
        app.patch(at(&invitation, "/rsvps/mine"))
            .from(&at(&invitation, "/"))
            .with_session(session.clone())
            .form(form)
            .await
            .assert_redirect_back_with_errors(&[field]);
    }
    assert_eq!(Rsvp::find_or_fail(rsvp.id).await?.name, rsvp.name);

    Ok(())
}
