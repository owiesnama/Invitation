use app::models::{Invitation, InvitationStatus, Rsvp, User, Wish};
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
    app.get(dashboard(&invitation, ""))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("counts.all", 2)
        .equals("counts.pending", 1)
        .equals("counts.with_media", 1)
        .equals("rsvps", json!(null));

    let mut invitation = Invitation::find_or_fail(invitation.id).await?;
    invitation.take_rsvps(true).await?;
    app.get(dashboard(&invitation, ""))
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
    app.get(dashboard(&invitation, ""))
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

    for page in ["", "/rsvps"] {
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
    for page in ["", "/rsvps"] {
        app.get(dashboard(&invitation, page))
            .acting_as(&owner)
            .await
            .assert_inertia()
            .equals("time_zone", "UTC");
    }

    Ok(())
}
