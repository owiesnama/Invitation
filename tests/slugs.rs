use app::models::{Invitation, InvitationStatus, User, Wish};
use app::testing::{at, dashboard};
use laravel::axum::http::Method;
use laravel::model::update;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

fn with_its_own_domain() -> Application {
    app::testing::configure()
        .with_env("INVITATION_DOMAINS", "owies-israa.test=owies-israa")
        .create()
}

async fn owner_of(invitation: &Invitation) -> laravel::Result<User> {
    Ok(User::find(invitation.user_id)
        .await?
        .expect("the invitation has an owner"))
}

async fn at_slug(slug: &str) -> laravel::Result<Invitation> {
    Ok(Invitation::find_by_slug(slug)
        .await?
        .expect("an invitation is at the slug"))
}

/// Asks to move the invitation to `slug` and returns the error the dashboard shows, if any.
async fn rename(app: &Application, owner: &User, invitation: &Invitation, slug: &str) -> TestResponse {
    app.patch(dashboard(invitation, "/slug"))
        .acting_as(owner)
        .from(&dashboard(invitation, "/settings"))
        .form([("slug", slug)])
        .await
}

#[laravel::test]
async fn the_owner_moves_an_invitation_and_its_old_links_follow(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.slug("sara-and-omar"))
        .create()
        .await?;
    let owner = owner_of(&invitation).await?;
    let wish = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .approved()
        .create()
        .await?;

    let moved = rename(&app, &owner, &invitation, "Sara-Omar-2027").await;
    let renamed = at_slug("sara-omar-2027").await?;
    moved.assert_redirect_to(dashboard(&renamed, "/settings"));
    assert_eq!(renamed.id, invitation.id);
    assert_eq!(renamed.wishes().count().await?, 1);

    app.get(dashboard(&renamed, "/settings"))
        .acting_as(&owner)
        .with_session(json!({}))
        .await
        .assert_inertia()
        .equals("invitation.slug", "sara-omar-2027")
        .equals("invitation.url", "http://sara-omar-2027.localhost:8000");
    app.get(at(&renamed, "/"))
        .await
        .assert_inertia()
        .equals("approved_wishes.0.name", wish.name.as_str());

    // Every read guests make at the old address is sent to the same place at the new one, query and all...
    for path in [
        "/",
        "/og-card.jpg",
        "/photo.jpg?v=1",
        &format!("/wishes/{}/media?v=2", wish.id),
    ] {
        app.get(at(&invitation, path))
            .await
            .assert_status(302)
            .assert_redirect_to(at(&renamed, path));
    }
    // A file's redirect, whose path a CDN may take for a file's, is never kept, nor does it carry a cookie.
    for path in ["/og-card.jpg", "/photo.jpg?v=1", &format!("/wishes/{}/media", wish.id)] {
        let response = app.get(at(&invitation, path)).await;
        response
            .assert_status(302)
            .assert_header("cache-control", "private, no-store");
        if !path.starts_with("/wishes") {
            response.assert_header_missing("set-cookie");
        }
    }

    // ...but a form isn't, as it would arrive as a GET without its wish.
    app.post(at(&invitation, "/wishes"))
        .form([("name", "Khalid"), ("message", "Mabrouk!")])
        .await
        .assert_not_found();
    app.delete(at(&invitation, "/wishes/mine/media"))
        .await
        .assert_not_found();
    app.patch(at(&invitation, "/wishes/mine"))
        .form([("name", "Khalid"), ("message", "Mabrouk!")])
        .await
        .assert_not_found();
    assert_eq!(renamed.wishes().count().await?, 1);

    // The owner's old dashboard address follows it.
    app.get(dashboard(&invitation, "/settings"))
        .acting_as(&owner)
        .await
        .assert_redirect_to(dashboard(&renamed, "/settings"));

    Ok(())
}

#[laravel::test]
async fn the_owner_is_told_the_address_changed(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = owner_of(&invitation).await?;

    app.patch(dashboard(&invitation, "/slug"))
        .acting_as(&owner)
        .form([("slug", "a-new-address")])
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Dashboard/Settings")
        .flash("address", "changed")
        .equals("can_change_address", true);

    Ok(())
}

#[laravel::test]
async fn an_old_address_stays_its_invitations_and_can_be_taken_back(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.slug("first-address"))
        .create()
        .await?;
    let owner = owner_of(&invitation).await?;
    rename(&app, &owner, &invitation, "second-address")
        .await
        .assert_redirect();
    let moved = at_slug("second-address").await?;

    // Nobody else can have it and receive this invitation's guests: not a new invitation, a copy, or a rename.
    let someone = User::factory().create().await?;
    let theirs = Invitation::factory().for_(Invitation::user, &someone).create().await?;
    app.post("/dashboard/invitations")
        .acting_as(&someone)
        .from("/dashboard/invitations/create")
        .form([("slug", "first-address")])
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.slug", "taken");
    app.post(dashboard(&theirs, "/copies"))
        .acting_as(&someone)
        .from(&dashboard(&theirs, "/settings"))
        .form([("slug", "first-address")])
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.slug", "taken");
    rename(&app, &someone, &theirs, "first-address")
        .await
        .assert_redirect_to(dashboard(&theirs, "/settings"));
    app.get(dashboard(&theirs, "/settings"))
        .acting_as(&someone)
        .await
        .assert_status(200);
    assert!(Invitation::find_by_slug("first-address").await?.is_none());
    app.command(&format!(
        "invitation:create first-address --owner={} --force",
        someone.email
    ))
    .await
    .assert_error_output_contains("is taken");

    // Its own invitation goes back to it, and the address it leaves sends guests on instead.
    rename(&app, &owner, &moved, "first-address").await.assert_redirect();
    let back = at_slug("first-address").await?;
    assert_eq!(back.id, invitation.id);
    app.get(at(&back, "/")).await.assert_inertia().component("Invitation");
    app.get(at(&moved, "/?from=whatsapp"))
        .await
        .assert_redirect_to(at(&back, "/?from=whatsapp"));

    Ok(())
}

#[laravel::test]
async fn a_new_address_follows_the_same_rules_as_a_new_invitations(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.slug("our-wedding"))
        .create()
        .await?;
    let owner = owner_of(&invitation).await?;
    Invitation::factory()
        .state(|invitation, _| invitation.slug("someone-elses"))
        .create()
        .await?;

    for (slug, problem) in [
        ("www", "unavailable"),
        ("no", "unavailable"),
        ("-dashes-", "unavailable"),
        ("someone-elses", "taken"),
    ] {
        app.patch(dashboard(&invitation, "/slug"))
            .acting_as(&owner)
            .from(&dashboard(&invitation, "/settings"))
            .form([("slug", slug)])
            .follow_redirects()
            .await
            .assert_inertia()
            .equals("errors.slug", problem);
    }

    // Asking for the address it has changes nothing.
    rename(&app, &owner, &invitation, "our-wedding")
        .await
        .assert_redirect_to(dashboard(&invitation, "/settings"));
    assert_eq!(at_slug("our-wedding").await?.id, invitation.id);

    Ok(())
}

#[laravel::test]
async fn deleting_an_invitation_frees_every_address_it_had(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.slug("used-before"))
        .create()
        .await?;
    let owner = owner_of(&invitation).await?;
    rename(&app, &owner, &invitation, "used-now").await.assert_redirect();
    let moved = at_slug("used-now").await?;

    app.delete(dashboard(&moved, ""))
        .acting_as(&owner)
        .form([("slug", "used-now")])
        .await
        .assert_redirect();

    app.get(at(&invitation, "/")).await.assert_not_found();
    let someone = User::factory().create().await?;
    for slug in ["used-before", "used-now"] {
        app.post("/dashboard/invitations")
            .acting_as(&someone)
            .form([("slug", slug)])
            .await
            .assert_redirect();
        assert_eq!(at_slug(slug).await?.user_id, someone.id);
    }

    Ok(())
}

#[laravel::test(app = with_its_own_domain)]
async fn an_invitation_at_a_domain_of_its_own_keeps_its_address(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.slug("owies-israa"))
        .create()
        .await?;
    let owner = owner_of(&invitation).await?;

    app.patch(dashboard(&invitation, "/slug"))
        .acting_as(&owner)
        .form([("slug", "owies-and-israa")])
        .await
        .assert_forbidden();
    app.get(dashboard(&invitation, "/settings"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("can_change_address", false);
    assert_eq!(at_slug("owies-israa").await?.id, invitation.id);
    app.get("http://owies-israa.test/")
        .await
        .assert_inertia()
        .component("Invitation");

    Ok(())
}

#[laravel::test]
async fn an_invitation_leaves_only_a_few_addresses_behind(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.slug("address-0"))
        .create()
        .await?;
    let owner = owner_of(&invitation).await?;

    let mut current = invitation.clone();
    for n in 1..=5 {
        rename(&app, &owner, &current, &format!("address-{n}"))
            .await
            .assert_redirect_to(format!("/dashboard/invitations/address-{n}/settings"));
        current = at_slug(&format!("address-{n}")).await?;
    }

    // A sixth would keep one more from everyone else...
    app.patch(dashboard(&current, "/slug"))
        .acting_as(&owner)
        .from(&dashboard(&current, "/settings"))
        .form([("slug", "address-6")])
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.slug", "too_many");

    // ...but going back to one it had, in any order, doesn't, and leaves the others redirecting to it.
    rename(&app, &owner, &current, "address-0")
        .await
        .assert_redirect_to("/dashboard/invitations/address-0/settings");
    let back = at_slug("address-0").await?;
    assert_eq!(back.id, invitation.id);
    for n in 1..=5 {
        app.get(format!("http://address-{n}.localhost:8000/"))
            .await
            .assert_redirect_to(at(&back, "/"));
    }
    app.request(Method::HEAD, "http://address-3.localhost:8000/og-card.jpg")
        .await
        .assert_status(302)
        .assert_redirect_to(at(&back, "/og-card.jpg"));

    Ok(())
}

#[laravel::test]
async fn an_old_address_of_a_hidden_invitation_answers_nothing(app: Application) -> laravel::Result<()> {
    for (n, status) in [
        InvitationStatus::Draft,
        InvitationStatus::Unpublished,
        InvitationStatus::Archived,
    ]
    .into_iter()
    .enumerate()
    {
        let invitation = Invitation::factory()
            .state(move |invitation, _| invitation.slug(format!("hidden-{n}")))
            .create()
            .await?;
        let owner = owner_of(&invitation).await?;
        rename(&app, &owner, &invitation, &format!("moved-{n}"))
            .await
            .assert_redirect();
        at_slug(&format!("moved-{n}")).await?.move_to(status).await?;

        for path in ["/", "/og-card.jpg", "/photo.jpg"] {
            app.get(at(&invitation, path)).await.assert_not_found();
        }
    }

    Ok(())
}

#[laravel::test]
async fn an_old_address_of_an_ended_invitation_leads_to_the_page_saying_so(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.slug("ended-before"))
        .create()
        .await?;
    let owner = owner_of(&invitation).await?;
    rename(&app, &owner, &invitation, "ended-after").await.assert_redirect();
    let mut moved = at_slug("ended-after").await?;
    update!(moved {
        expires_at: Some(laravel::now().timestamp())
    })
    .await?;
    app.travel(1.hour());

    app.get(at(&invitation, "/")).await.assert_redirect_to(at(&moved, "/"));
    app.get(at(&moved, "/")).await.assert_inertia().component("Closed");
    // What the page held is gone at either address.
    app.get(at(&moved, "/og-card.jpg")).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn deleting_an_account_frees_its_invitations_old_addresses(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.slug("account-was-here"))
        .create()
        .await?;
    let owner = owner_of(&invitation).await?;
    rename(&app, &owner, &invitation, "account-moved")
        .await
        .assert_redirect();

    app.delete("/account")
        .acting_as(&owner)
        .form([("password", "password"), ("email", owner.email.as_str())])
        .await
        .assert_redirect();
    assert!(User::find(owner.id).await?.is_none(), "the account is gone");

    let someone = User::factory().create().await?;
    app.post("/dashboard/invitations")
        .acting_as(&someone)
        .form([("slug", "account-was-here")])
        .await
        .assert_redirect();
    assert_eq!(at_slug("account-was-here").await?.user_id, someone.id);

    Ok(())
}
