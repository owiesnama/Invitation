use app::models::{Invitation, InvitationStatus, User, Wish};
use app::testing::{at, dashboard};
use laravel::model::update;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

fn with_its_own_domain() -> Application {
    app::testing::configure()
        .with_env("INVITATION_DOMAINS", "owies-israa.test=owies-israa")
        .create()
}

async fn in_state(status: InvitationStatus) -> laravel::Result<Invitation> {
    Invitation::factory()
        .state(move |invitation, _| invitation.status(status))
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

/// What guests can reach at an invitation's address, so a hidden one hides all of it.
async fn assert_hidden_from_guests(app: &Application, invitation: &Invitation, wish: &Wish) {
    app.get(at(invitation, "/")).await.assert_not_found();
    app.get(at(invitation, "/og-card.jpg")).await.assert_not_found();
    app.get(at(invitation, "/photo.jpg")).await.assert_not_found();
    app.get(at(invitation, &format!("/wishes/{}/media", wish.id)))
        .await
        .assert_not_found();
    app.post(at(invitation, "/wishes"))
        .form([("name", "Khalid"), ("message", "Mabrouk!")])
        .await
        .assert_not_found();
}

#[laravel::test]
async fn a_new_invitation_is_published_once_its_owner_applies_their_details(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let invitation = Invitation::create_for(&owner, "sara-and-omar").await?;

    app.get(dashboard(&invitation, ""))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("invitation.state", "draft")
        .equals("publishing_problems", json!(["details"]));

    // Until then guests would only meet the placeholder.
    app.post(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, ""))
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.status", "details");
    assert_eq!(reload(&invitation).await?.status, InvitationStatus::Draft);

    let mut invitation = reload(&invitation).await?;
    invitation.save_wedding(&app::support::wedding::placeholder()).await?;

    app.post(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, ""))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("state", "published");

    assert_eq!(reload(&invitation).await?.status, InvitationStatus::Published);
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .component("Invitation");

    Ok(())
}

#[laravel::test]
async fn guests_reach_nothing_of_an_invitation_that_is_not_published(app: Application) -> laravel::Result<()> {
    for status in [
        InvitationStatus::Draft,
        InvitationStatus::Unpublished,
        InvitationStatus::Archived,
    ] {
        let invitation = in_state(status).await?;
        let wish = Wish::factory()
            .for_(Wish::invitation, &invitation)
            .approved()
            .with_photo("invitations/x/photo.jpg")
            .with_approved_media()
            .create()
            .await?;

        assert_hidden_from_guests(&app, &invitation, &wish).await;
        assert_eq!(
            invitation.wishes().count().await?,
            1,
            "nothing was added for {status:?}"
        );
    }

    Ok(())
}

#[laravel::test]
async fn unpublishing_keeps_the_wishes_for_publishing_again(app: Application) -> laravel::Result<()> {
    let invitation = in_state(InvitationStatus::Published).await?;
    let owner = owner_of(&invitation).await?;
    let wish = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .approved()
        .create()
        .await?;

    app.delete(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, ""))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("state", "unpublished");
    assert_hidden_from_guests(&app, &invitation, &wish).await;

    app.post(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .await
        .assert_redirect();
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

    app.post(dashboard(&invitation, "/archive"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, ""))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("state", "archived");
    assert_eq!(reload(&invitation).await?.status, InvitationStatus::Archived);

    // It has to come back from the archive first.
    app.post(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, ""))
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.status", "archived");
    assert_eq!(reload(&invitation).await?.status, InvitationStatus::Archived);

    app.delete(dashboard(&invitation, "/archive"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, ""))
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
    let mut invitation = in_state(InvitationStatus::Published).await?;
    let owner = owner_of(&invitation).await?;
    let wish = Wish::factory().for_(Wish::invitation, &invitation).create().await?;
    update!(invitation {
        expires_at: Some(laravel::now().timestamp())
    })
    .await?;
    app.travel(1.hour());

    assert_hidden_from_guests(&app, &invitation, &wish).await;
    app.get(dashboard(&invitation, ""))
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
    app.post(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, ""))
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.status", "expired");
    assert_eq!(reload(&invitation).await?.status, InvitationStatus::Unpublished);
    assert_eq!(reload(&invitation).await?.state(), "unpublished");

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

#[laravel::test(app = with_its_own_domain)]
async fn an_invitation_at_a_domain_of_its_own_stays_published(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.slug("owies-israa"))
        .create()
        .await?;
    let owner = owner_of(&invitation).await?;

    app.delete(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .await
        .assert_forbidden();
    app.post(dashboard(&invitation, "/archive"))
        .acting_as(&owner)
        .await
        .assert_forbidden();
    app.get(dashboard(&invitation, ""))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("can_take_offline", false);

    assert_eq!(reload(&invitation).await?.status, InvitationStatus::Published);
    app.get("http://owies-israa.test/")
        .await
        .assert_inertia()
        .component("Invitation");

    Ok(())
}
