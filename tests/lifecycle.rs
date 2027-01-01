use app::models::{Invitation, InvitationStatus, User, Wish};
use app::testing::{at, dashboard, guest_session};
use laravel::model::update;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, civil};

fn with_its_own_domain() -> Application {
    app::testing::configure()
        .with_env("INVITATION_DOMAINS", "owies-israa.test=owies-israa")
        .create()
}

/// A wall clock in Tokyo, nine hours ahead of UTC, so a check made in UTC would be off by a day.
fn in_tokyo(year: i16, month: i8, day: i8, hour: i8) -> Timestamp {
    civil::date(year, month, day)
        .at(hour, 0, 0, 0)
        .in_tz("Asia/Tokyo")
        .expect("Tokyo is a time zone")
        .timestamp()
}

/// An invitation whose wedding is on 10 June 2026 in Tokyo.
async fn on_the_tenth_of_june() -> laravel::Result<Invitation> {
    let mut invitation = Invitation::factory().create().await?;
    let mut wedding = app::support::wedding::placeholder();
    wedding.day = civil::date(2026, 6, 10);
    wedding.time_zone = "Asia/Tokyo".to_string();
    invitation.save_wedding(&wedding).await?;

    Ok(invitation)
}

async fn owner_of(invitation: &Invitation) -> laravel::Result<User> {
    Ok(User::find(invitation.user_id)
        .await?
        .expect("the invitation has an owner"))
}

/// Whether the page offers the form, and whether a guest can send, change and take back a wish.
async fn assert_wishes(app: &Application, invitation: &Invitation, open: bool) -> laravel::Result<()> {
    app.get(at(invitation, "/"))
        .await
        .assert_inertia()
        .equals("wishes_open", open);

    let before = invitation.wishes().count().await?;
    let sent = app
        .post(at(invitation, "/wishes"))
        .from(&at(invitation, "/"))
        .form([("name", "Khalid"), ("message", "Mabrouk!")])
        .follow_redirects()
        .await;
    let theirs = Wish::factory()
        .for_(Wish::invitation, invitation)
        .with_photo("wishes/photo.png")
        .create()
        .await?;
    storage::put("wishes/photo.png", "a guest's photo").await?;
    let changed = app
        .patch(at(invitation, "/wishes/mine"))
        .from(&at(invitation, "/"))
        .with_session(guest_session(invitation, theirs.id))
        .form([("name", "Khalid"), ("message", "Changed")])
        .follow_redirects()
        .await;
    let kept = Wish::find_or_fail(theirs.id).await?;

    if open {
        assert_eq!(invitation.wishes().count().await?, before + 2);
        assert_eq!(kept.message, "Changed");
    } else {
        sent.assert_inertia().equals("errors.wish", "closed");
        changed.assert_inertia().equals("errors.wish", "closed");
        app.delete(at(invitation, "/wishes/mine/media"))
            .from(&at(invitation, "/"))
            .with_session(guest_session(invitation, theirs.id))
            .follow_redirects()
            .await
            .assert_inertia()
            .equals("errors.wish", "closed");

        assert_eq!(invitation.wishes().count().await?, before + 1, "only the one made here");
        assert_eq!(kept.message, theirs.message);
        assert_eq!(
            Wish::find_or_fail(theirs.id).await?.media_path.as_deref(),
            Some("wishes/photo.png")
        );
    }

    Ok(())
}

#[laravel::test]
async fn wishes_stay_open_for_thirty_days_after_the_day_where_it_takes_place(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = on_the_tenth_of_june().await?;

    for (moment, open) in [
        (in_tokyo(2026, 6, 9, 12), true),
        (in_tokyo(2026, 6, 11, 12), true),
        // The 30th day after is still open, to its last hour in Tokyo, which is still that afternoon in UTC...
        (in_tokyo(2026, 7, 10, 23), true),
        // ...and from midnight in Tokyo they are closed, while it's still the 10th in UTC.
        (in_tokyo(2026, 7, 11, 1), false),
        (in_tokyo(2027, 1, 1, 12), false),
    ] {
        app.travel_to(moment);
        assert_wishes(&app, &invitation, open).await?;
    }

    // The wishes already sent stay on show, and with the couple.
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .component("Invitation");
    app.get(dashboard(&invitation, "/wishes"))
        .acting_as(&owner_of(&invitation).await?)
        .await
        .assert_inertia()
        .equals("counts.all", 8);

    Ok(())
}

#[laravel::test]
async fn an_invitation_that_keeps_wishes_open_has_no_window(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let mut invitation = on_the_tenth_of_june().await?;
    update!(invitation { wishes_stay_open: true }).await?;

    app.travel_to(in_tokyo(2027, 6, 1, 12));
    assert_wishes(&app, &invitation, true).await?;

    Ok(())
}

#[laravel::test]
async fn an_expired_invitation_shows_only_that_it_has_ended(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let mut invitation = Invitation::factory()
        .state(|invitation, _| invitation.slug("it-has-ended"))
        .create()
        .await?;
    let photo = format!("invitations/{}/photo-v1.jpg", invitation.id);
    storage::put(&photo, "the couple's photo").await?;
    storage::put("wishes/photo.png", "a guest's photo").await?;
    let wish = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .approved()
        .with_photo("wishes/photo.png")
        .with_approved_media()
        .create()
        .await?;
    update!(invitation {
        photo: Some(photo),
        expires_at: Some(laravel::now().timestamp()),
    })
    .await?;
    app.travel(1.hour());

    let wedding = invitation.wedding();
    let page = app.get(at(&invitation, "/")).await;
    page.assert_inertia()
        .component("Closed")
        .equals("groom.ar", wedding.groom.ar.as_str())
        .equals("bride.en", wedding.bride.en.as_str())
        .missing("approved_wishes")
        .missing("photo")
        .missing("music");
    page.assert_dont_see("og:image").assert_dont_see(wish.message.as_str());

    for path in ["/og-card.jpg", "/photo.jpg", &format!("/wishes/{}/media", wish.id)] {
        app.get(at(&invitation, path)).await.assert_not_found();
    }
    app.post(at(&invitation, "/wishes"))
        .form([("name", "Khalid"), ("message", "Mabrouk!")])
        .await
        .assert_not_found();

    // The couple keep everything.
    app.get(dashboard(&invitation, "/wishes"))
        .acting_as(&owner_of(&invitation).await?)
        .await
        .assert_inertia()
        .equals("wishes.data.0.message", wish.message.as_str());

    Ok(())
}

#[laravel::test]
async fn an_invitation_guests_never_had_stays_a_plain_404_after_its_end(app: Application) -> laravel::Result<()> {
    for status in [
        InvitationStatus::Draft,
        InvitationStatus::Unpublished,
        InvitationStatus::Archived,
    ] {
        let invitation = Invitation::factory()
            .state(move |invitation, _| invitation.status(status).expires_at(Some(Timestamp::UNIX_EPOCH)))
            .create()
            .await?;

        app.get(at(&invitation, "/")).await.assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn the_operator_sets_and_clears_when_an_invitation_ends(app: Application) -> laravel::Result<()> {
    let invitation = on_the_tenth_of_june().await?;

    app.command(&format!("invitation:expire {} --at=2026-08-01", invitation.slug))
        .await
        .assert_successful();
    let ends = Invitation::find_or_fail(invitation.id).await?.expires_at;
    assert_eq!(ends, Some(in_tokyo(2026, 8, 1, 0)), "at the start of that day in Tokyo");

    app.travel_to(in_tokyo(2026, 7, 31, 23));
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .component("Invitation");
    app.travel_to(in_tokyo(2026, 8, 1, 1));
    app.get(at(&invitation, "/")).await.assert_inertia().component("Closed");

    app.command(&format!("invitation:expire {} --never", invitation.slug))
        .await
        .assert_successful();
    assert_eq!(Invitation::find_or_fail(invitation.id).await?.expires_at, None);
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .component("Invitation");

    app.command(&format!("invitation:expire {} --at=tomorrow", invitation.slug))
        .await
        .assert_error_output_contains("isn't a day");
    app.command("invitation:expire nobody-here --never")
        .await
        .assert_error_output_contains("no invitation");
    app.command(&format!("invitation:expire {}", invitation.slug))
        .await
        .assert_error_output_contains("Pass --at");
    app.command(&format!(
        "invitation:expire {} --at=2026-08-01 --never",
        invitation.slug
    ))
    .await
    .assert_failed();
    assert_eq!(Invitation::find_or_fail(invitation.id).await?.expires_at, None);

    Ok(())
}

#[laravel::test(app = with_its_own_domain)]
async fn ending_a_kept_invitation_asks_first(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.slug("owies-israa"))
        .create()
        .await?;

    app.command("invitation:expire owies-israa --at=2026-08-01")
        .expects_confirmation(
            "`owies-israa` is served at a domain of its own or as the platform's home page. End it anyway?",
            false,
        )
        .await
        .assert_successful();
    assert_eq!(Invitation::find_or_fail(invitation.id).await?.expires_at, None);

    app.command("invitation:expire owies-israa --at=2026-08-01")
        .expects_confirmation(
            "`owies-israa` is served at a domain of its own or as the platform's home page. End it anyway?",
            true,
        )
        .await
        .assert_successful();
    assert!(Invitation::find_or_fail(invitation.id).await?.expires_at.is_some());

    app.command("invitation:expire owies-israa --never")
        .await
        .assert_successful();
    app.command("invitation:expire owies-israa --at=2026-08-01 --force")
        .await
        .assert_successful();
    assert!(Invitation::find_or_fail(invitation.id).await?.expires_at.is_some());

    Ok(())
}
