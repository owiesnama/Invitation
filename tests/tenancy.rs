use app::http::handlers::wishes::own_wish_key;
use app::models::{Invitation, MediaKind, Rsvp, User, Wish, WishStatus};
use app::testing::{at, dashboard, guest_session, rsvp_session};
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

const A_WISH: [(&str, &str); 2] = [("name", "Khalid"), ("message", "Mabrouk!")];
const AN_ANSWER: [(&str, &str); 2] = [("name", "Mallory"), ("attending", "false")];

fn with_its_own_domain() -> Application {
    app::testing::configure()
        .with_env("INVITATION_DOMAINS", "owies-israa.test=owies-israa")
        .create()
}

/// With retention switched on and a mailer that delivers; the test fakes it.
fn retaining() -> Application {
    app::testing::configure()
        .with_envs([
            ("STORAGE_EXPIRE", "true"),
            ("MAIL_MAILER", "resend"),
            ("RESEND_API_KEY", ""),
        ])
        .create()
}

async fn named(slug: &'static str) -> laravel::Result<Invitation> {
    Invitation::factory()
        .state(move |invitation, _| invitation.slug(slug))
        .create()
        .await
}

#[laravel::test]
async fn an_invitation_answers_only_at_its_own_subdomain(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;

    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .component("Invitation");
    app.get("http://nobody-here.localhost:8000/").await.assert_not_found();
    app.get("/").await.assert_inertia().component("Marketing/Landing");
    app.get(at(&invitation, "/dashboard")).await.assert_not_found();

    Ok(())
}

#[laravel::test(app = with_its_own_domain)]
async fn an_invitation_with_a_domain_of_its_own_answers_there_too(app: Application) -> laravel::Result<()> {
    let invitation = named("owies-israa").await?;
    let wish = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .approved()
        .create()
        .await?;

    app.get("http://owies-israa.test/")
        .await
        .assert_inertia()
        .component("Invitation")
        .equals("approved_wishes.0.name", &wish.name);
    app.get("http://owies-israa.test/admin")
        .await
        .assert_redirect_to("http://localhost:8000/dashboard");
    app.get("http://owies-israa.test/admin/login")
        .await
        .assert_redirect_to("http://localhost:8000/login");

    Ok(())
}

#[laravel::test(app = with_its_own_domain)]
async fn an_invitation_with_a_domain_of_its_own_sends_its_subdomain_there(app: Application) -> laravel::Result<()> {
    let invitation = named("owies-israa").await?;
    let wish = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .approved()
        .with_approved_media()
        .create()
        .await?;

    // Guests share one address, so one session and one link preview, whichever link they followed...
    for path in [
        "/",
        "/?from=whatsapp",
        "/og-card.jpg",
        &format!("/wishes/{}/media", wish.id),
    ] {
        app.get(at(&invitation, path))
            .await
            .assert_status(302)
            .assert_redirect_to(format!("http://owies-israa.test{path}"));
    }
    for path in ["/og-card.jpg", "/photo.jpg"] {
        app.get(at(&invitation, path))
            .await
            .assert_status(302)
            .assert_header("cache-control", "private, no-store")
            .assert_header_missing("set-cookie");
    }

    // ...and a form sent to the subdomain isn't redirected, as it would arrive as a GET without its wish.
    app.post(at(&invitation, "/wishes"))
        .form(A_WISH)
        .await
        .assert_not_found();
    assert_eq!(invitation.wishes().count().await?, 1);

    Ok(())
}

fn with_the_home_invitation() -> Application {
    app::testing::configure()
        .with_env("PLATFORM_HOME_INVITATION", "sara-omar")
        .create()
}

#[laravel::test(app = with_the_home_invitation)]
async fn the_home_pages_invitation_stays_at_its_subdomain(app: Application) -> laravel::Result<()> {
    let invitation = named("sara-omar").await?;

    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .component("Invitation");

    Ok(())
}

#[laravel::test]
async fn www_is_the_platform(app: Application) -> laravel::Result<()> {
    named("someone-else").await?;

    for (path, to) in [
        ("/", "http://localhost:8000"),
        ("/login", "http://localhost:8000/login"),
        (
            "/dashboard/invitations/someone-else",
            "http://localhost:8000/dashboard/invitations/someone-else",
        ),
    ] {
        app.get(format!("http://www.localhost:8000{path}"))
            .await
            .assert_status(301)
            .assert_redirect_to(to);
    }

    Ok(())
}

#[laravel::test]
async fn guests_see_only_the_wishes_sent_to_the_invitation_they_open(app: Application) -> laravel::Result<()> {
    let ours = Invitation::factory().create().await?;
    let theirs = Invitation::factory().create().await?;
    let our_wish = Wish::factory()
        .for_(Wish::invitation, &ours)
        .approved()
        .create()
        .await?;
    Wish::factory()
        .for_(Wish::invitation, &theirs)
        .approved()
        .create()
        .await?;

    app.get(at(&ours, "/"))
        .await
        .assert_inertia()
        .has_count("approved_wishes", 1)
        .equals("approved_wishes.0.name", &our_wish.name);

    app.post(at(&theirs, "/wishes"))
        .from(&at(&theirs, "/"))
        .form(A_WISH)
        .await
        .assert_redirect_back_without_errors();

    let sent = Wish::query()
        .filter(Wish::name.eq("Khalid"))
        .first()
        .await?
        .expect("the wish was stored");
    assert_eq!(sent.invitation_id, theirs.id);

    Ok(())
}

#[laravel::test]
async fn a_guests_session_on_one_invitation_gives_nothing_on_another(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    storage::put("wishes/photo.png", "a photo").await?;

    let ours = Invitation::factory().create().await?;
    let theirs = Invitation::factory().create().await?;
    let their_wish = Wish::factory()
        .for_(Wish::invitation, &theirs)
        .with_photo("wishes/photo.png")
        .create()
        .await?;

    // A session that remembers a wish of theirs, whether under their key or forged under ours...
    for session in [
        guest_session(&theirs, their_wish.id),
        guest_session(&ours, their_wish.id),
    ] {
        app.get(at(&ours, "/"))
            .with_session(session.clone())
            .await
            .assert_inertia()
            .equals("own_wish", json!(null));

        app.patch(at(&ours, "/wishes/mine"))
            .from(&at(&ours, "/"))
            .with_session(session.clone())
            .form([("name", "Mallory"), ("message", "Edited")])
            .await
            .assert_redirect_back_with_errors(&["wish"]);

        app.delete(at(&ours, "/wishes/mine/media")).with_session(session).await;
    }

    let untouched = Wish::find_or_fail(their_wish.id).await?;
    assert_eq!(untouched.message, their_wish.message);
    assert_eq!(untouched.status, WishStatus::Pending);
    assert_eq!(untouched.media_path.as_deref(), Some("wishes/photo.png"));
    disk.assert_exists("wishes/photo.png").await;

    Ok(())
}

/// A session that remembers another invitation's answer, under its key or forged under ours, finds and changes nothing.
async fn assert_their_answer_is_out_of_reach(
    app: &Application,
    ours: &Invitation,
    our_address: &str,
    their_rsvp: &Rsvp,
) -> laravel::Result<()> {
    let theirs = Invitation::find_or_fail(their_rsvp.invitation_id).await?;

    for session in [rsvp_session(&theirs, their_rsvp.id), rsvp_session(ours, their_rsvp.id)] {
        app.get(format!("{our_address}/"))
            .with_session(session.clone())
            .await
            .assert_inertia()
            .equals("own_rsvp", json!(null));

        app.patch(format!("{our_address}/rsvps/mine"))
            .from(&format!("{our_address}/"))
            .with_session(session)
            .form(AN_ANSWER)
            .follow_redirects()
            .await
            .assert_inertia()
            .equals("errors.rsvp", "not_editable");
    }

    let untouched = Rsvp::find_or_fail(their_rsvp.id).await?;
    assert_eq!(
        (untouched.name, untouched.attending, untouched.guests),
        (their_rsvp.name.clone(), true, their_rsvp.guests)
    );

    Ok(())
}

#[laravel::test]
async fn a_guests_answer_on_one_invitation_gives_nothing_on_another(app: Application) -> laravel::Result<()> {
    let ours = Invitation::factory().taking_rsvps().create().await?;
    let theirs = Invitation::factory().taking_rsvps().create().await?;
    let their_rsvp = Rsvp::factory().for_(Rsvp::invitation, &theirs).create().await?;

    assert_their_answer_is_out_of_reach(&app, &ours, &at(&ours, ""), &their_rsvp).await?;

    // Their answer in the session doesn't count as one here, so the guest answers ours anew.
    app.post(at(&ours, "/rsvps"))
        .from(&at(&ours, "/"))
        .with_session(rsvp_session(&ours, their_rsvp.id))
        .form(AN_ANSWER)
        .await
        .assert_redirect_back_without_errors();
    assert_eq!(ours.rsvps().count().await?, 1);
    assert_eq!(theirs.rsvps().count().await?, 1);

    Ok(())
}

#[laravel::test(app = with_its_own_domain)]
async fn a_guests_answer_gives_nothing_at_another_invitations_own_domain(app: Application) -> laravel::Result<()> {
    let ours = Invitation::factory()
        .taking_rsvps()
        .state(|invitation, _| invitation.slug("owies-israa"))
        .create()
        .await?;
    let theirs = Invitation::factory().taking_rsvps().create().await?;
    let their_rsvp = Rsvp::factory().for_(Rsvp::invitation, &theirs).create().await?;

    assert_their_answer_is_out_of_reach(&app, &ours, "http://owies-israa.test", &their_rsvp).await?;

    // An answer sent to its subdomain isn't redirected, as it would arrive as a GET without its answer.
    app.post(at(&ours, "/rsvps")).form(AN_ANSWER).await.assert_not_found();
    app.post("http://owies-israa.test/rsvps")
        .from("http://owies-israa.test/")
        .form(AN_ANSWER)
        .await
        .assert_redirect_back_without_errors();
    assert_eq!(ours.rsvps().count().await?, 1);
    assert_eq!(theirs.rsvps().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_busy_invitation_does_not_use_up_a_guests_answers_on_another(app: Application) -> laravel::Result<()> {
    let busy = Invitation::factory().taking_rsvps().create().await?;
    let quiet = Invitation::factory().taking_rsvps().create().await?;
    let rsvp = Rsvp::factory().for_(Rsvp::invitation, &busy).create().await?;

    for _ in 0..6 {
        app.patch(at(&busy, "/rsvps/mine"))
            .from(&at(&busy, "/"))
            .with_session(rsvp_session(&busy, rsvp.id))
            .form(AN_ANSWER)
            .await
            .assert_redirect_back_without_errors();
    }
    app.post(at(&busy, "/rsvps"))
        .from(&at(&busy, "/"))
        .form(AN_ANSWER)
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.rsvp", "throttled");

    app.post(at(&quiet, "/rsvps"))
        .from(&at(&quiet, "/"))
        .form(AN_ANSWER)
        .await
        .assert_redirect_back_without_errors();
    assert_eq!(quiet.rsvps().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn attachments_are_served_only_at_their_invitations_host(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    storage::put("wishes/photo.png", "a photo").await?;

    let ours = Invitation::factory().create().await?;
    let theirs = Invitation::factory().create().await?;
    let their_wish = Wish::factory()
        .for_(Wish::invitation, &theirs)
        .approved()
        .with_photo("wishes/photo.png")
        .with_approved_media()
        .create()
        .await?;
    let media = format!("/wishes/{}/media", their_wish.id);

    app.get(at(&theirs, &media)).await.assert_ok();
    app.get(at(&ours, &media)).await.assert_not_found();
    app.get(at(&ours, &media))
        .with_session(guest_session(&ours, their_wish.id))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn no_attachment_in_any_state_is_served_at_another_invitations_host(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    storage::put("wishes/photo.png", "a photo").await?;

    let ours = Invitation::factory().create().await?;
    let theirs = named("owies-israa").await?;
    let wish = || {
        Wish::factory()
            .for_(Wish::invitation, &theirs)
            .approved()
            .with_photo("wishes/photo.png")
    };
    let their_wishes = [
        wish().with_approved_media().create().await?,
        wish().with_approved_media().with_private_media().create().await?,
        wish().create().await?,
        wish()
            .state(|wish, _| wish.media_status(WishStatus::Rejected))
            .create()
            .await?,
    ];

    for their_wish in their_wishes {
        let media = format!("/wishes/{}/media", their_wish.id);
        // Their sender's session, carried to our host, and our own session naming their wish.
        app.get(at(&theirs, &media))
            .with_session(guest_session(&theirs, their_wish.id))
            .await
            .assert_ok();
        for session in [
            guest_session(&theirs, their_wish.id),
            guest_session(&ours, their_wish.id),
        ] {
            app.get(at(&ours, &media))
                .with_session(session)
                .await
                .assert_not_found();
        }
        app.get(at(&ours, &media)).await.assert_not_found();
        app.get(dashboard(&ours, &media))
            .acting_as(&User::find_or_fail(ours.user_id).await?)
            .await
            .assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn a_busy_invitation_does_not_use_up_a_guests_attempts_on_another(app: Application) -> laravel::Result<()> {
    let busy = Invitation::factory().create().await?;
    let quiet = Invitation::factory().create().await?;
    let wish = Wish::factory().for_(Wish::invitation, &busy).create().await?;

    for _ in 0..6 {
        app.patch(at(&busy, "/wishes/mine"))
            .from(&at(&busy, "/"))
            .with_session(guest_session(&busy, wish.id))
            .form(A_WISH)
            .await
            .assert_redirect_back_without_errors();
    }
    app.post(at(&busy, "/wishes"))
        .from(&at(&busy, "/"))
        .form(A_WISH)
        .await
        .assert_redirect_back_with_errors(&["wish"]);

    app.post(at(&quiet, "/wishes"))
        .from(&at(&quiet, "/"))
        .form(A_WISH)
        .await
        .assert_redirect_back_without_errors();

    assert_eq!(quiet.wishes().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn an_owner_cannot_reach_another_owners_invitation(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    storage::put("wishes/photo.png", "a photo").await?;

    let ours = Invitation::factory().create().await?;
    let owner = User::find_or_fail(ours.user_id).await?;
    let theirs = Invitation::factory().create().await?;
    let their_wish = Wish::factory()
        .for_(Wish::invitation, &theirs)
        .with_photo("wishes/photo.png")
        .create()
        .await?;
    let their_rsvp = Rsvp::factory().for_(Rsvp::invitation, &theirs).create().await?;
    let wish = format!("/wishes/{}", their_wish.id);
    let media = format!("/wishes/{}/media", their_wish.id);
    let rsvp = format!("/rsvps/{}", their_rsvp.id);

    for page in [
        "",
        "/overview",
        "/wishes",
        "/package",
        "/settings",
        "/edit",
        "/theme",
        "/preview",
        "/share-card",
        "/rsvps",
        "/rsvps/export",
        "/wishes/export",
        media.as_str(),
    ] {
        app.get(dashboard(&theirs, page))
            .acting_as(&owner)
            .await
            .assert_forbidden();
    }

    app.patch(dashboard(&theirs, "/theme"))
        .acting_as(&owner)
        .form([("theme", "emerald")])
        .await
        .assert_forbidden();
    app.patch(dashboard(&theirs, "/theme-settings"))
        .acting_as(&owner)
        .form([("palette", "night")])
        .await
        .assert_forbidden();
    app.patch(dashboard(&theirs, "/music"))
        .acting_as(&owner)
        .form([("music", "none")])
        .await
        .assert_forbidden();
    app.patch(dashboard(&theirs, "/rsvp-settings"))
        .acting_as(&owner)
        .form([("takes_rsvps", "true")])
        .await
        .assert_forbidden();
    app.delete(dashboard(&theirs, "/photo"))
        .acting_as(&owner)
        .await
        .assert_forbidden();
    app.patch(dashboard(&theirs, "/details"))
        .acting_as(&owner)
        .json(serde_json::to_value(theirs.wedding())?)
        .await
        .assert_forbidden();
    app.patch(dashboard(&theirs, &wish))
        .acting_as(&owner)
        .form([("status", "approved")])
        .await
        .assert_forbidden();
    app.patch(dashboard(&theirs, &media))
        .acting_as(&owner)
        .form([("status", "approved")])
        .await
        .assert_forbidden();
    app.delete(dashboard(&theirs, &wish))
        .acting_as(&owner)
        .await
        .assert_forbidden();
    app.delete(dashboard(&theirs, &rsvp))
        .acting_as(&owner)
        .await
        .assert_forbidden();
    for path in ["/publication", "/archive"] {
        app.post(dashboard(&theirs, path))
            .acting_as(&owner)
            .await
            .assert_forbidden();
        app.delete(dashboard(&theirs, path))
            .acting_as(&owner)
            .await
            .assert_forbidden();
    }
    app.patch(dashboard(&theirs, "/slug"))
        .acting_as(&owner)
        .form([("slug", "taken-from-them")])
        .await
        .assert_forbidden();
    assert!(Invitation::find_by_slug("taken-from-them").await?.is_none());

    // ...nor through their own invitation's address with someone else's wish in it.
    app.patch(dashboard(&ours, &wish))
        .acting_as(&owner)
        .form([("status", "approved")])
        .await
        .assert_not_found();
    app.delete(dashboard(&ours, &wish))
        .acting_as(&owner)
        .await
        .assert_not_found();
    app.delete(dashboard(&ours, &rsvp))
        .acting_as(&owner)
        .await
        .assert_not_found();
    app.get(dashboard(&ours, &media))
        .acting_as(&owner)
        .await
        .assert_not_found();
    app.patch(dashboard(&ours, &media))
        .acting_as(&owner)
        .form([("status", "approved")])
        .await
        .assert_not_found();

    let untouched = Wish::find_or_fail(their_wish.id).await?;
    assert_eq!(untouched.status, WishStatus::Pending);
    assert_eq!(untouched.media_status, WishStatus::Pending);
    assert_eq!(untouched.media_path.as_deref(), Some("wishes/photo.png"));
    disk.assert_exists("wishes/photo.png").await;
    let theirs_now = Invitation::find_or_fail(theirs.id).await?;
    assert_eq!(theirs_now.theme, "gold");
    assert_eq!(theirs_now.details, theirs.details);
    assert_eq!(theirs_now.status, theirs.status);
    assert!(!theirs_now.takes_rsvps);
    assert!(Rsvp::find(their_rsvp.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn an_owner_of_two_invitations_changes_only_the_one_they_open(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let changed = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    let other = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    let mut details = serde_json::to_value(changed.wedding())?;
    details["groom"]["en"] = json!("Omar");

    app.patch(dashboard(&changed, "/theme"))
        .from(&dashboard(&changed, "/theme"))
        .acting_as(&owner)
        .form([("theme", "emerald")])
        .await
        .assert_redirect_back_without_errors();
    app.patch(dashboard(&changed, "/details"))
        .from(&dashboard(&changed, "/theme"))
        .acting_as(&owner)
        .json(details)
        .await
        .assert_redirect_back_without_errors();

    app.get(at(&changed, "/"))
        .await
        .assert_inertia()
        .equals("theme", "emerald")
        .equals("wedding.groom.en", "Omar");
    app.get(at(&other, "/"))
        .await
        .assert_inertia()
        .equals("theme", "gold")
        .equals("wedding.groom.en", "Groom's name");
    assert_eq!(Invitation::find_or_fail(other.id).await?.details, other.details);

    Ok(())
}

#[laravel::test]
async fn a_guest_who_wrote_before_the_move_keeps_their_wish(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    storage::put("wishes/photo.png", "a photo").await?;

    let invitation = named(Invitation::MOVED_IN).await?;
    let wish = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_photo("wishes/photo.png")
        .with_private_media()
        .create()
        .await?;
    let old_session = json!({ "guest_wish_id": wish.id });

    app.get(at(&invitation, "/"))
        .with_session(old_session.clone())
        .await
        .assert_session_has(&own_wish_key(&invitation), wish.id)
        .assert_session_missing("guest_wish_id")
        .assert_inertia()
        .equals("own_wish.name", &wish.name);

    app.get(at(&invitation, &format!("/wishes/{}/media", wish.id)))
        .with_session(old_session.clone())
        .await
        .assert_ok();

    app.patch(at(&invitation, "/wishes/mine"))
        .from(&at(&invitation, "/"))
        .with_session(old_session)
        .form([("name", "Khalid"), ("message", "Edited after the move")])
        .await
        .assert_redirect_back_without_errors();

    assert_eq!(Wish::find_or_fail(wish.id).await?.message, "Edited after the move");

    Ok(())
}

#[laravel::test]
async fn an_old_session_gives_nothing_on_another_invitation(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    storage::put("wishes/photo.png", "a photo").await?;

    let ours = named(Invitation::MOVED_IN).await?;
    let theirs = Invitation::factory().create().await?;
    let their_wish = Wish::factory()
        .for_(Wish::invitation, &theirs)
        .with_photo("wishes/photo.png")
        .with_private_media()
        .create()
        .await?;
    let old_session = json!({ "guest_wish_id": their_wish.id });

    app.get(at(&ours, "/"))
        .with_session(old_session.clone())
        .await
        .assert_session_missing(&own_wish_key(&ours))
        .assert_inertia()
        .equals("own_wish", json!(null));

    app.get(at(&ours, &format!("/wishes/{}/media", their_wish.id)))
        .with_session(old_session.clone())
        .await
        .assert_not_found();

    app.patch(at(&ours, "/wishes/mine"))
        .from(&at(&ours, "/"))
        .with_session(old_session.clone())
        .form([("name", "Mallory"), ("message", "Edited")])
        .await
        .assert_redirect_back_with_errors(&["wish"]);

    app.delete(at(&ours, "/wishes/mine/media"))
        .with_session(old_session)
        .await;

    let untouched = Wish::find_or_fail(their_wish.id).await?;
    assert_eq!(untouched.message, their_wish.message);
    assert_eq!(untouched.media_path.as_deref(), Some("wishes/photo.png"));
    disk.assert_exists("wishes/photo.png").await;

    Ok(())
}

#[laravel::test]
async fn guests_cannot_send_wishes_through_the_platform(app: Application) -> laravel::Result<()> {
    Invitation::factory().create().await?;

    app.post("/wishes").form(A_WISH).await.assert_not_found();
    app.patch("/wishes/mine").form(A_WISH).await.assert_not_found();
    app.get("/og-card.jpg").await.assert_not_found();

    assert_eq!(Wish::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn only_the_moved_in_invitation_reads_old_sessions(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let wish = Wish::factory().for_(Wish::invitation, &invitation).create().await?;

    app.get(at(&invitation, "/"))
        .with_session(json!({ "guest_wish_id": wish.id }))
        .await
        .assert_session_missing(&own_wish_key(&invitation))
        .assert_inertia()
        .equals("own_wish", json!(null));

    Ok(())
}

/// Production until the platform has a domain of its own: the platform's home sends visitors to the one wedding.
fn sending_the_platform_home_to_an_invitation() -> Application {
    app::testing::configure()
        .with_envs([
            ("INVITATION_DOMAINS", "owies-israa.test=owies-israa"),
            ("PLATFORM_HOME_INVITATION", "owies-israa"),
        ])
        .create()
}

#[laravel::test(app = sending_the_platform_home_to_an_invitation)]
async fn the_platform_home_can_send_visitors_to_an_invitation(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let invitation = Invitation::factory()
        .for_(Invitation::user, &owner)
        .state(|invitation, _| invitation.slug("owies-israa"))
        .create()
        .await?;

    app.get("/").await.assert_redirect_to("http://owies-israa.test");
    app.get("http://owies-israa.test/")
        .await
        .assert_inertia()
        .component("Invitation");
    app.get("/login").await.assert_inertia().component("Login");
    app.get("/dashboard")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Dashboard/Invitations")
        .equals("invitations.0.slug", invitation.slug.as_str());

    Ok(())
}

#[laravel::test]
async fn a_package_belongs_to_its_invitation_alone(app: Application) -> laravel::Result<()> {
    let bought = Invitation::factory().with_package("premium").create().await?;
    let owner = User::find_or_fail(bought.user_id).await?;
    let theirs = Invitation::factory()
        .state(|invitation, _| invitation.theme("emerald"))
        .create()
        .await?;
    let other = User::find_or_fail(theirs.user_id).await?;
    // The owner's second invitation has no package of its own either.
    let second = Invitation::factory().for_(Invitation::user, &owner).create().await?;

    app.get(dashboard(&bought, "/package"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("package.slug", "premium");
    for (invitation, user) in [(&theirs, &other), (&second, &owner)] {
        app.get(dashboard(invitation, "/package"))
            .acting_as(user)
            .await
            .assert_inertia()
            .equals("package", serde_json::Value::Null);
        app.get(dashboard(invitation, "/edit"))
            .acting_as(user)
            .await
            .assert_inertia()
            .equals("package", serde_json::Value::Null);
    }

    Ok(())
}

#[laravel::test]
async fn an_owners_numbers_count_only_their_own_invitations_answers(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let ours = Invitation::factory()
        .for_(Invitation::user, &owner)
        .taking_rsvps()
        .create()
        .await?;
    // The same owner's other invitation, and someone else's.
    let our_other = Invitation::factory()
        .for_(Invitation::user, &owner)
        .taking_rsvps()
        .create()
        .await?;
    let theirs = Invitation::factory().taking_rsvps().create().await?;
    Rsvp::factory()
        .for_(Rsvp::invitation, &ours)
        .state(|rsvp, _| rsvp.guests(2))
        .create()
        .await?;
    for invitation in [&our_other, &theirs] {
        Rsvp::factory()
            .for_(Rsvp::invitation, invitation)
            .state(|rsvp, _| rsvp.guests(5))
            .count(3)
            .create()
            .await?;
        Rsvp::factory()
            .for_(Rsvp::invitation, invitation)
            .declined()
            .create()
            .await?;
    }

    app.get(dashboard(&ours, "/rsvps"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("rsvps.data", 1)
        .equals("rsvps.total", 1)
        .equals("statistics.answers", 1)
        .equals("statistics.people", 2)
        .equals("statistics.declined", 0);
    app.get(dashboard(&ours, "/overview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("rsvps.answers", 1)
        .equals("rsvps.people", 2);

    Ok(())
}

#[laravel::test]
async fn searching_finds_only_the_invitations_own_wishes_and_answers(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let ours = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    let our_other = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    let theirs = Invitation::factory().create().await?;
    for invitation in [&ours, &our_other, &theirs] {
        Wish::factory()
            .for_(Wish::invitation, invitation)
            .state(|wish, _| wish.message("Mabrouk from Khalid"))
            .count(25)
            .create()
            .await?;
        Rsvp::factory()
            .for_(Rsvp::invitation, invitation)
            .state(|rsvp, _| rsvp.name("Khalid"))
            .count(30)
            .create()
            .await?;
    }
    Wish::factory()
        .for_(Wish::invitation, &ours)
        .state(|wish, _| wish.message("Mabrouk from Khalid"))
        .create()
        .await?;

    app.get(dashboard(&ours, "/wishes?q=Khalid&page=2"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("wishes.total", 26)
        .has_count("wishes.data", 6)
        .equals("counts.all", 26);
    app.get(dashboard(&ours, "/rsvps?q=Khalid&attending=true&page=2"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("rsvps.total", 30)
        .has_count("rsvps.data", 5);

    Ok(())
}

#[laravel::test]
async fn searching_answers_by_their_note_stays_within_the_invitation(app: Application) -> laravel::Result<()> {
    let ours = Invitation::factory().taking_rsvps().create().await?;
    let theirs = Invitation::factory().taking_rsvps().create().await?;
    for (invitation, name) in [(&ours, "Sara"), (&theirs, "Mallory")] {
        Rsvp::factory()
            .for_(Rsvp::invitation, invitation)
            .state(move |rsvp, _| rsvp.name(name).note(Some("Khalid's sister".to_string())))
            .create()
            .await?;
    }

    app.get(dashboard(&ours, "/rsvps?q=sister"))
        .acting_as(&User::find_or_fail(ours.user_id).await?)
        .await
        .assert_inertia()
        .equals("rsvps.total", 1)
        .equals("rsvps.data.0.name", "Sara");
    app.get(dashboard(&ours, "/rsvps?q=sister&attending=true"))
        .acting_as(&User::find_or_fail(ours.user_id).await?)
        .await
        .assert_inertia()
        .equals("rsvps.total", 1);

    Ok(())
}

#[laravel::test]
async fn an_owners_downloads_hold_only_the_invitations_own_rows(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let ours = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    let our_other = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    let theirs = Invitation::factory().create().await?;
    for (invitation, name) in [(&ours, "Ours"), (&our_other, "Our other"), (&theirs, "Theirs")] {
        Wish::factory()
            .for_(Wish::invitation, invitation)
            .state(move |wish, _| wish.name(name))
            .create()
            .await?;
        Rsvp::factory()
            .for_(Rsvp::invitation, invitation)
            .state(move |rsvp, _| rsvp.name(name))
            .create()
            .await?;
    }

    for export in ["/rsvps/export", "/wishes/export"] {
        let file = app.get(dashboard(&ours, export)).acting_as(&owner).await.text();
        let rows: Vec<&str> = file.trim_end().split("\r\n").skip(1).collect();
        assert_eq!(rows.len(), 1, "{export}");
        assert!(rows[0].starts_with("\"Ours\","), "{export}: {}", rows[0]);
    }

    Ok(())
}

#[laravel::test(app = with_its_own_domain)]
async fn the_downloads_are_not_at_an_invitations_own_domain(app: Application) -> laravel::Result<()> {
    let invitation = named("owies-israa").await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    for export in ["/rsvps/export", "/wishes/export"] {
        app.get(format!("http://owies-israa.test{export}"))
            .acting_as(&owner)
            .await
            .assert_not_found();
        app.get(at(&invitation, export))
            .acting_as(&owner)
            .await
            .assert_not_found();
        app.get(format!("http://owies-israa.test{}", dashboard(&invitation, export)))
            .acting_as(&owner)
            .await
            .assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn an_invitations_storage_counts_only_its_own_files(app: Application) -> laravel::Result<()> {
    let ours = Invitation::factory().create().await?;
    let theirs = Invitation::factory().create().await?;
    let owner = User::find_or_fail(ours.user_id).await?;
    Wish::factory()
        .for_(Wish::invitation, &ours)
        .with_media(MediaKind::Photo, "invitations/1/wishes/ours.png", 1000)
        .create()
        .await?;
    Wish::factory()
        .for_(Wish::invitation, &theirs)
        .with_media(MediaKind::Photo, "invitations/2/wishes/theirs.png", 50_000)
        .create()
        .await?;
    Wish::factory()
        .for_(Wish::invitation, &theirs)
        .with_media(MediaKind::Video, "invitations/2/wishes/theirs.mp4", 70_000)
        .create()
        .await?;

    assert_eq!(ours.storage_used().await?.total(), 1000);
    assert_eq!(theirs.storage_used().await?.total(), 120_000);
    app.get(dashboard(&ours, "/package"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("storage.used", 1000)
        .equals("storage.by_kind.video", 0);

    Ok(())
}

#[laravel::test]
async fn one_invitations_full_storage_never_refuses_anothers_upload(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let full = Invitation::factory().with_package("basic").create().await?;
    let roomy = Invitation::factory().with_package("basic").create().await?;
    Wish::factory()
        .for_(Wish::invitation, &full)
        .with_media(MediaKind::Video, "invitations/1/wishes/big.mp4", 500 * 1024 * 1024)
        .create()
        .await?;

    app.get(at(&full, "/"))
        .await
        .assert_inertia()
        .equals("wish_media", serde_json::json!([]));
    app.get(at(&roomy, "/"))
        .await
        .assert_inertia()
        .equals("wish_media", serde_json::json!(["photo"]));
    app.post(at(&roomy, "/wishes"))
        .from(&at(&roomy, "/"))
        .form([("name", "Khalid"), ("message", "Mabrouk!"), ("media_kind", "photo")])
        .attach(
            "media",
            laravel::http::client::Attachment::fake_image("photo.png", 32, 32),
        )
        .await
        .assert_redirect_back_without_errors();
    assert!(roomy.storage_used().await?.photos > 0);

    Ok(())
}

#[laravel::test]
async fn pruning_one_invitations_unused_files_leaves_anothers_alone(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let ours = Invitation::factory().create().await?;
    let mut theirs = Invitation::factory().create().await?;
    let month_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(30 * 24 * 60 * 60);
    let mut paths = Vec::new();
    // The same names in both folders: only ours are unused.
    for invitation in [&ours, &theirs] {
        for name in [
            "wishes/photo.png",
            "photo-01.jpg",
            "wishes/in-use-0.png",
            "wishes/in-use-1.png",
        ] {
            paths.push(format!("invitations/{}/{name}", invitation.id));
        }
    }
    for path in &paths {
        disk.put(path, "a file").await?;
        let file = disk.path(path)?.expect("a fake disk is local");
        std::fs::File::options()
            .write(true)
            .open(file)?
            .set_modified(month_ago)?;
    }
    for (invitation, names) in [
        (&ours, &["wishes/in-use-0.png", "wishes/in-use-1.png"][..]),
        (
            &theirs,
            &["wishes/photo.png", "wishes/in-use-0.png", "wishes/in-use-1.png"][..],
        ),
    ] {
        for name in names {
            let path = format!("invitations/{}/{name}", invitation.id);
            Wish::factory()
                .for_(Wish::invitation, invitation)
                .state(move |wish, _| wish.media_kind(Some(MediaKind::Photo)).media_path(Some(path.clone())))
                .create()
                .await?;
        }
    }
    let photo = format!("invitations/{}/photo-01.jpg", theirs.id);
    laravel::model::update!(theirs { photo: Some(photo) }).await?;

    app.command("storage:prune --move")
        .await
        .assert_successful()
        .assert_error_output_contains("Quarantined 2 files");

    for path in &paths[..4] {
        let unused = path.ends_with("/wishes/photo.png") || path.ends_with("/photo-01.jpg");
        if unused {
            disk.assert_missing(path).await;
        } else {
            disk.assert_exists(path).await;
        }
    }
    for path in &paths[4..] {
        disk.assert_exists(path).await;
    }

    Ok(())
}

#[laravel::test]
async fn deleting_an_invitation_never_touches_anothers_files(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let ours = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    // Theirs at an id that begins with ours, so a folder matched by prefix alone would take its files.
    let mut theirs = Invitation::factory().create().await?;
    while theirs.id < ours.id * 10 + 1 {
        theirs = Invitation::factory().create().await?;
    }
    assert_eq!(theirs.id, ours.id * 10 + 1);
    let mut paths = Vec::new();
    for invitation in [&ours, &theirs] {
        let attachment = format!("invitations/{}/wishes/photo.png", invitation.id);
        for path in [
            attachment.clone(),
            format!("invitations/{}/photo-01.jpg", invitation.id),
            format!("share-cards/{}/card.jpg", invitation.id),
        ] {
            disk.put(&path, "a file").await?;
            paths.push(path);
        }
        Wish::factory()
            .for_(Wish::invitation, invitation)
            .state(move |wish, _| {
                wish.media_kind(Some(MediaKind::Photo))
                    .media_path(Some(attachment.clone()))
            })
            .create()
            .await?;
    }

    app.delete(dashboard(&ours, ""))
        .acting_as(&owner)
        .form([("slug", ours.slug.as_str())])
        .await
        .assert_redirect_to("/dashboard");

    for path in &paths[..3] {
        disk.assert_missing(path).await;
    }
    for path in &paths[3..] {
        disk.assert_exists(path).await;
    }
    assert!(theirs.wishes().first().await?.is_some());

    Ok(())
}

#[laravel::test(app = retaining)]
async fn expiring_one_invitations_attachments_never_touches_anothers(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let mail = laravel::mail::fake();
    let mut ours = Invitation::factory().create().await?;
    ours.set_expiry(Some(laravel::now().timestamp())).await?;
    // Theirs ends a day later, so it is due nothing when ours is removed; and the other, still running, never is.
    let mut theirs = Invitation::factory().create().await?;
    theirs
        .set_expiry(Some(laravel::now().timestamp().checked_add(24.hours())?))
        .await?;
    let running = Invitation::factory().create().await?;
    let mut wishes = Vec::new();
    for invitation in [&ours, &theirs, &running] {
        let path = format!("invitations/{}/wishes/photo.png", invitation.id);
        disk.put(&path, "a file").await?;
        wishes.push(
            Wish::factory()
                .for_(Wish::invitation, invitation)
                .state(move |wish, _| {
                    wish.media_kind(Some(MediaKind::Photo))
                        .media_path(Some(path.clone()))
                        .media_bytes(Some(6_u64))
                })
                .create()
                .await?,
        );
    }

    app.travel((76 * 24).hours());
    app.command("storage:expire").await.assert_successful();
    app.travel((14 * 24).hours());
    app.command("storage:expire")
        .await
        .assert_successful()
        .assert_error_output_contains("Removed 1 attachments of 1 invitations");

    let ours_now = Wish::find_or_fail(wishes[0].id).await?;
    assert_eq!(ours_now.media_path, None);
    disk.assert_missing(wishes[0].media_path.as_deref().expect("it had one"))
        .await;
    for wish in &wishes[1..] {
        assert_eq!(Wish::find_or_fail(wish.id).await?.media_path, wish.media_path);
        disk.assert_exists(wish.media_path.as_deref().expect("it has one"))
            .await;
    }
    assert_eq!(Invitation::find_or_fail(theirs.id).await?.files_removed_at, None);
    let owner = User::find_or_fail(ours.user_id).await?;
    mail.assert_sent_times::<app::mail::AttachmentsWillBeRemoved>(2)
        .assert_sent_to::<app::mail::AttachmentsWillBeRemoved>(&owner);

    Ok(())
}

#[laravel::test]
async fn each_tab_shows_only_its_own_invitation(app: Application) -> laravel::Result<()> {
    let ours = Invitation::factory().taking_rsvps().create().await?;
    let owner = User::find_or_fail(ours.user_id).await?;
    let theirs = Invitation::factory()
        .with_package("premium")
        .taking_rsvps()
        .create()
        .await?;
    let waiting = Wish::factory().for_(Wish::invitation, &ours).create().await?;
    Wish::factory()
        .for_(Wish::invitation, &theirs)
        .count(3)
        .create()
        .await?;
    Wish::factory()
        .for_(Wish::invitation, &theirs)
        .with_media(MediaKind::Video, "invitations/2/wishes/theirs.mp4", 70_000)
        .create()
        .await?;
    Rsvp::factory()
        .for_(Rsvp::invitation, &theirs)
        .count(2)
        .create()
        .await?;

    app.get(dashboard(&ours, "/overview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Dashboard/Overview")
        .equals("invitation.slug", ours.slug.as_str())
        .equals("counts.all", 1)
        .equals("counts.pending", 1)
        .equals("counts.with_media", 0)
        .has_count("waiting", 1)
        .equals("waiting.0.id", waiting.id)
        .equals("rsvps.answers", 0)
        .equals("share.url", at(&ours, ""));
    app.get(dashboard(&ours, "/wishes"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("invitation.slug", ours.slug.as_str())
        .equals("wishes.total", 1)
        .equals("counts.all", 1);
    app.get(dashboard(&ours, "/package"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("invitation.slug", ours.slug.as_str())
        .equals("package", json!(null))
        .equals("storage.used", 0);
    app.get(dashboard(&ours, "/settings"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("invitation.slug", ours.slug.as_str())
        .equals("has_package", false);

    Ok(())
}

#[laravel::test]
async fn the_list_holds_only_the_accounts_invitations_and_their_own_numbers(app: Application) -> laravel::Result<()> {
    let ours = Invitation::factory().create().await?;
    let owner = User::find_or_fail(ours.user_id).await?;
    let theirs = Invitation::factory().create().await?;
    Wish::factory().for_(Wish::invitation, &theirs).create().await?;

    let response = app.get("/dashboard").acting_as(&owner).await;
    response
        .assert_inertia()
        .has_count("invitations", 1)
        .equals("invitations.0.slug", ours.slug.as_str())
        // Another invitation's wish waiting is not this one's next step.
        .equals("invitations.0.next", "share");
    assert!(!response.text().contains(&theirs.slug));

    app.get(dashboard(&theirs, "/share-card"))
        .acting_as(&owner)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn another_accounts_old_address_answers_as_an_unknown_one(app: Application) -> laravel::Result<()> {
    let theirs = Invitation::factory()
        .state(|invitation, _| invitation.slug("their-first-address"))
        .create()
        .await?;
    let their_owner = User::find_or_fail(theirs.user_id).await?;
    app.patch(dashboard(&theirs, "/slug"))
        .acting_as(&their_owner)
        .form([("slug", "their-second-address")])
        .await
        .assert_redirect();
    let stranger = User::factory().create().await?;

    for path in ["", "/overview", "/settings", "/wishes?status=pending"] {
        let unknown = app
            .get(format!("/dashboard/invitations/never-anyones{path}"))
            .acting_as(&stranger)
            .await;
        let former = app
            .get(format!("/dashboard/invitations/their-first-address{path}"))
            .acting_as(&stranger)
            .await;
        unknown.assert_not_found();
        former.assert_not_found();
        // The same page, but for the address it echoes.
        assert_eq!(
            former.text().replace("their-first-address", "never-anyones"),
            unknown.text(),
            "{path}"
        );
    }

    Ok(())
}
