use app::http::handlers::wishes::own_wish_key;
use app::models::{Invitation, User, Wish, WishStatus};
use app::testing::{at, dashboard, guest_session};
use laravel::storage;
use laravel::testing::prelude::*;

const A_WISH: [(&str, &str); 2] = [("name", "Khalid"), ("message", "Mabrouk!")];

fn with_its_own_domain() -> Application {
    app::testing::configure()
        .with_env("INVITATION_DOMAINS", "owies-israa.test=owies-israa")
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
    app.get("/").await.assert_inertia().component("Home");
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
    let wish = format!("/wishes/{}", their_wish.id);
    let media = format!("/wishes/{}/media", their_wish.id);

    for page in ["", "/edit", "/theme", "/preview", "/share-card", media.as_str()] {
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
        .assert_redirect_to(dashboard(&invitation, ""));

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

    app.get(dashboard(&bought, ""))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("package.slug", "premium");
    for (invitation, user) in [(&theirs, &other), (&second, &owner)] {
        app.get(dashboard(invitation, ""))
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
