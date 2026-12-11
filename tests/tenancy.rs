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
    let ours = Invitation::factory().create().await?;
    let theirs = Invitation::factory().create().await?;
    let their_wish = Wish::factory().for_(Wish::invitation, &theirs).create().await?;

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

    for page in ["", "/theme", "/preview", "/share-card", media.as_str()] {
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

    let untouched = Wish::find_or_fail(their_wish.id).await?;
    assert_eq!(untouched.status, WishStatus::Pending);
    assert_eq!(untouched.media_status, WishStatus::Pending);
    assert_eq!(Invitation::find_or_fail(theirs.id).await?.theme, "gold");

    Ok(())
}
