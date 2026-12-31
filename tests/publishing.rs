use app::models::{Invitation, InvitationStatus, User, Wish};
use app::testing::{at, dashboard, guest_session};
use laravel::model::update;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

const A_PHOTO: &str = "wishes/photo.png";

fn with_its_own_domain() -> Application {
    app::testing::configure()
        .with_env("INVITATION_DOMAINS", "owies-israa.test=owies-israa")
        .create()
}

fn as_the_platform_home() -> Application {
    app::testing::configure()
        .with_env("PLATFORM_HOME_INVITATION", "owies-israa")
        .create()
}

async fn in_state(status: InvitationStatus) -> laravel::Result<Invitation> {
    Invitation::factory()
        .state(move |invitation, _| invitation.status(status))
        .with_package("premium")
        .create()
        .await
}

async fn owner_of(invitation: &Invitation) -> laravel::Result<User> {
    Ok(User::find(invitation.user_id)
        .await?
        .expect("the invitation has an owner"))
}

async fn reload(invitation: &Invitation) -> laravel::Result<Invitation> {
    Ok(Invitation::find(invitation.id)
        .await?
        .expect("the invitation is still there"))
}

/// A published invitation with a photo, and an approved wish with its attachment stored: everything guests reach.
async fn with_everything_guests_reach() -> laravel::Result<(Invitation, Wish)> {
    let mut invitation = in_state(InvitationStatus::Published).await?;
    let photo = format!("invitations/{}/photo-v1.jpg", invitation.id);
    storage::put(&photo, "the couple's photo").await?;
    storage::put(A_PHOTO, "a guest's photo").await?;
    update!(invitation { photo: Some(photo) }).await?;
    let wish = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .approved()
        .with_photo(A_PHOTO)
        .with_approved_media()
        .create()
        .await?;

    Ok((invitation, wish))
}

/// Every read guests make of a published invitation answers, so a 404 afterwards is the state's doing.
async fn assert_reached_by_guests(app: &Application, invitation: &Invitation, wish: &Wish) {
    app.get(at(invitation, "/")).await.assert_ok();
    app.get(at(invitation, "/og-card.jpg")).await.assert_ok();
    app.get(at(invitation, "/photo.jpg")).await.assert_ok();
    app.get(at(invitation, &format!("/wishes/{}/media", wish.id)))
        .await
        .assert_ok();
}

/// What guests can reach at an invitation's address, so a hidden one hides all of it, their own wish included.
async fn assert_hidden_from_guests(app: &Application, invitation: &Invitation, wish: &Wish) {
    app.get(at(invitation, "/")).await.assert_not_found();
    assert_hidden_from_guests_but_its_page(app, invitation, wish).await;
}

/// Everything at an invitation's address but its page, which an ended one keeps to say so.
async fn assert_hidden_from_guests_but_its_page(app: &Application, invitation: &Invitation, wish: &Wish) {
    app.get(at(invitation, "/og-card.jpg")).await.assert_not_found();
    app.get(at(invitation, "/photo.jpg")).await.assert_not_found();
    app.get(at(invitation, &format!("/wishes/{}/media", wish.id)))
        .await
        .assert_not_found();
    app.post(at(invitation, "/wishes"))
        .form([("name", "Khalid"), ("message", "Mabrouk!")])
        .await
        .assert_not_found();
    app.patch(at(invitation, "/wishes/mine"))
        .with_session(guest_session(invitation, wish.id))
        .form([("name", "Khalid"), ("message", "Changed")])
        .await
        .assert_not_found();
    app.delete(at(invitation, "/wishes/mine/media"))
        .with_session(guest_session(invitation, wish.id))
        .await
        .assert_not_found();
}

/// The move is refused with this reason, shown on the invitation's page.
async fn assert_refused(
    app: &Application,
    owner: &User,
    invitation: &Invitation,
    method: &str,
    path: &str,
    reason: &str,
) {
    let request = match method {
        "post" => app.post(dashboard(invitation, path)),
        _ => app.delete(dashboard(invitation, path)),
    };

    // Each is refused on the tab it is made from.
    let tab = if path == "/archive" { "/settings" } else { "/overview" };
    request
        .acting_as(owner)
        .from(&dashboard(invitation, tab))
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.publication", reason);
}

#[laravel::test]
async fn a_new_invitation_is_published_once_its_owner_applies_their_details(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let invitation = Invitation::create_for(&owner, "sara-and-omar").await?;

    app.get(dashboard(&invitation, "/overview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("invitation.state", "draft")
        .equals("publishing_problems", json!(["package", "details"]));
    assert_refused(&app, &owner, &invitation, "post", "/publication", "package").await;

    app.command(&format!("package:grant {} basic --paid=99 --note=x", invitation.slug))
        .await
        .assert_successful();
    app.get(dashboard(&invitation, "/overview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("publishing_problems", json!(["details"]));

    // Until then guests would only meet the placeholder.
    assert_refused(&app, &owner, &invitation, "post", "/publication", "details").await;
    assert_eq!(reload(&invitation).await?.status, InvitationStatus::Draft);

    let mut invitation = reload(&invitation).await?;
    invitation.save_wedding(&app::support::wedding::placeholder()).await?;

    app.post(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/edit"))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("state", "published");

    assert_eq!(reload(&invitation).await?.status, InvitationStatus::Published);
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .component("Invitation");

    // Publishing again isn't a move there is to make.
    assert_refused(&app, &owner, &invitation, "post", "/publication", "published").await;

    Ok(())
}

#[laravel::test]
async fn guests_reach_nothing_of_an_invitation_that_is_not_published(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;

    for status in [
        InvitationStatus::Draft,
        InvitationStatus::Unpublished,
        InvitationStatus::Archived,
    ] {
        let (mut invitation, wish) = with_everything_guests_reach().await?;
        assert_reached_by_guests(&app, &invitation, &wish).await;

        invitation.move_to(status).await?;

        assert_hidden_from_guests(&app, &invitation, &wish).await;
        assert_eq!(
            invitation.wishes().count().await?,
            1,
            "nothing was added for {status:?}"
        );
        let untouched = Wish::find_or_fail(wish.id).await?;
        assert_eq!(untouched.name, wish.name);
        assert_eq!(untouched.message, wish.message);
        assert_eq!(untouched.media_path.as_deref(), Some(A_PHOTO));
        disk.assert_exists(A_PHOTO).await;
    }

    Ok(())
}

#[laravel::test]
async fn unpublishing_keeps_the_wishes_for_publishing_again(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let (invitation, wish) = with_everything_guests_reach().await?;
    let owner = owner_of(&invitation).await?;

    app.delete(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/wishes"))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("state", "unpublished");
    assert_hidden_from_guests(&app, &invitation, &wish).await;
    assert_refused(&app, &owner, &invitation, "delete", "/publication", "not_published").await;

    app.post(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .await
        .assert_redirect();
    assert_reached_by_guests(&app, &invitation, &wish).await;
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("approved_wishes.0.name", wish.name.as_str());

    Ok(())
}

#[laravel::test]
async fn an_archived_invitation_comes_back_unpublished(app: Application) -> laravel::Result<()> {
    let invitation = in_state(InvitationStatus::Published).await?;
    let owner = owner_of(&invitation).await?;

    assert_refused(&app, &owner, &invitation, "delete", "/archive", "not_archived").await;

    app.post(dashboard(&invitation, "/archive"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/overview"))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("state", "archived");
    assert_eq!(reload(&invitation).await?.status, InvitationStatus::Archived);

    // It has to come back from the archive first, and is only archived once.
    assert_refused(&app, &owner, &invitation, "post", "/publication", "archived").await;
    assert_refused(&app, &owner, &invitation, "post", "/archive", "archived").await;
    assert_refused(&app, &owner, &invitation, "delete", "/publication", "not_published").await;
    assert_eq!(reload(&invitation).await?.status, InvitationStatus::Archived);

    app.delete(dashboard(&invitation, "/archive"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/overview"))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("state", "restored");
    assert_eq!(reload(&invitation).await?.status, InvitationStatus::Unpublished);

    Ok(())
}

#[laravel::test]
async fn an_expired_invitation_leaves_its_guests_and_cannot_be_published_again(
    app: Application,
) -> laravel::Result<()> {
    storage::fake("local")?;
    let (mut invitation, wish) = with_everything_guests_reach().await?;
    let owner = owner_of(&invitation).await?;
    update!(invitation {
        expires_at: Some(laravel::now().timestamp())
    })
    .await?;
    app.travel(1.hour());

    // Its page says it has ended, and nothing else it held is served.
    app.get(at(&invitation, "/")).await.assert_inertia().component("Closed");
    assert_hidden_from_guests_but_its_page(&app, &invitation, &wish).await;
    app.get(dashboard(&invitation, "/overview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("invitation.state", "expired")
        .equals("publishing_problems", json!(["expired"]));

    // Taken offline, it stays offline: publishing again waits for a new lifetime.
    app.delete(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .await
        .assert_redirect();
    assert_refused(&app, &owner, &invitation, "post", "/publication", "expired").await;
    let invitation = reload(&invitation).await?;
    assert_eq!(invitation.status, InvitationStatus::Unpublished);
    // The status wins: an unpublished invitation past its lifetime is unpublished, not expired.
    assert_eq!(invitation.state(), "unpublished");

    Ok(())
}

#[laravel::test]
async fn the_owner_previews_any_state_and_is_told_whether_guests_see_it(app: Application) -> laravel::Result<()> {
    let draft = in_state(InvitationStatus::Draft).await?;
    let published = in_state(InvitationStatus::Published).await?;

    for (invitation, hidden) in [(&draft, true), (&published, false)] {
        app.get(dashboard(invitation, "/preview"))
            .acting_as(&owner_of(invitation).await?)
            .await
            .assert_inertia()
            .component("Invitation")
            .equals("previewing", true)
            .equals("hidden_from_guests", hidden);
    }

    // Guests' pages never carry the notice.
    app.get(at(&published, "/"))
        .await
        .assert_inertia()
        .equals("hidden_from_guests", false);

    Ok(())
}

#[laravel::test]
async fn the_dashboard_lists_each_state_with_archived_ones_last(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    for (slug, status) in [
        ("archived-one", InvitationStatus::Archived),
        ("published-one", InvitationStatus::Published),
        ("draft-one", InvitationStatus::Draft),
    ] {
        Invitation::factory()
            .for_(Invitation::user, &owner)
            .state(move |invitation, _| invitation.slug(slug).status(status))
            .create()
            .await?;
    }

    app.get("/dashboard")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Dashboard/Invitations")
        .equals("invitations.0.state", "draft")
        .equals("invitations.1.state", "published")
        .equals("invitations.2.state", "archived")
        .equals("invitations.2.slug", "archived-one");

    Ok(())
}

/// Guests reach these invitations somewhere the configuration names, so only the operator takes them offline.
async fn assert_kept_published(app: &Application, invitation: &Invitation) -> laravel::Result<()> {
    let owner = owner_of(invitation).await?;

    app.delete(dashboard(invitation, "/publication"))
        .acting_as(&owner)
        .await
        .assert_forbidden();
    app.post(dashboard(invitation, "/archive"))
        .acting_as(&owner)
        .await
        .assert_forbidden();
    assert_refused(app, &owner, invitation, "post", "/publication", "published").await;
    app.get(dashboard(invitation, "/overview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("invitation.state", "published")
        .equals("can_take_offline", false);

    assert_eq!(reload(invitation).await?.status, InvitationStatus::Published);

    Ok(())
}

#[laravel::test(app = with_its_own_domain)]
async fn an_invitation_at_a_domain_of_its_own_stays_published(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.slug("owies-israa"))
        .create()
        .await?;

    assert_kept_published(&app, &invitation).await?;
    app.get("http://owies-israa.test/")
        .await
        .assert_inertia()
        .component("Invitation");

    Ok(())
}

#[laravel::test(app = as_the_platform_home)]
async fn the_platform_homes_invitation_stays_published(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.slug("owies-israa"))
        .create()
        .await?;

    assert_kept_published(&app, &invitation).await?;
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .component("Invitation");

    Ok(())
}
