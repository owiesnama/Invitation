use app::models::{Invitation, InvitationStatus, User, Wish, WishStatus};
use app::support::share_card::ShareCard;
use app::testing::{at, dashboard};
use laravel::model::update;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn the_home_page_leads_to_the_dashboard_once_signed_in(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    app.get("/")
        .await
        .assert_inertia()
        .component("Home")
        .equals("signed_in", false);

    app.get("/")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Home")
        .equals("signed_in", true);

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
    app.get("/login").await.assert_inertia().component("Login");
}

#[laravel::test]
async fn the_old_admin_login_address_leads_to_the_login_page(app: Application) {
    app.get("/admin/login").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn an_owner_can_sign_in(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    app.post("/login")
        .form([("email", owner.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&owner);

    app.post("/login")
        .from("/login")
        .form([("email", owner.email.as_str()), ("password", "wrong")])
        .await
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_dashboard_lists_even_a_lone_invitation(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let only = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    Invitation::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Dashboard/Invitations")
        .has_count("invitations", 1)
        .equals("invitations.0.slug", &only.slug)
        .equals("invitations.0.url", at(&only, ""))
        .equals("invitations.0.groom", "اسم العريس")
        .equals("invitations.0.state", "published")
        .equals("invitations.0.day", only.wedding().day.to_string())
        .equals("invitations.0.updated_at", only.updated_at.to_string())
        .equals(
            "invitations.0.card_url",
            dashboard(
                &only,
                &format!("/share-card?v={}", ShareCard::current(&only).await?.version),
            ),
        )
        .equals("invitations.0.next", "share");

    Ok(())
}

#[laravel::test]
async fn each_card_offers_what_its_invitation_needs_next(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let archived = in_state(&owner, InvitationStatus::Archived, true).await?;
    let published = in_state(&owner, InvitationStatus::Published, true).await?;
    let awaited = in_state(&owner, InvitationStatus::Published, true).await?;
    Wish::factory().for_(Wish::invitation, &awaited).create().await?;
    let unpaid = in_state(&owner, InvitationStatus::Draft, true).await?;
    let new = Invitation::create_for(&owner, "a-new-draft").await?;
    let someone_elses = Invitation::factory().create().await?;

    // Newest first, the archived one last.
    let response = app.get("/dashboard").acting_as(&owner).await;
    let list = response.assert_inertia();
    list.component("Dashboard/Invitations").has_count("invitations", 5);
    for (index, (invitation, next)) in [
        (&new, "details"),
        (&unpaid, "package"),
        (&awaited, "wishes"),
        (&published, "share"),
        (&archived, "restore"),
    ]
    .into_iter()
    .enumerate()
    {
        list.equals(&format!("invitations.{index}.slug"), invitation.slug.as_str())
            .equals(&format!("invitations.{index}.next"), next);
    }
    // A new draft's day would be the placeholder's, not theirs.
    list.equals("invitations.0.day", json!(null))
        .equals("invitations.0.state", "draft")
        .equals("invitations.4.state", "archived");
    assert!(
        !response.text().contains(&someone_elses.slug),
        "another account's invitation is never listed"
    );

    Ok(())
}

#[laravel::test]
async fn cards_name_the_theme_publishing_renewing_and_keeping_wishes(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let mut outside = Invitation::factory()
        .for_(Invitation::user, &owner)
        .with_package("basic")
        .state(|invitation, _| invitation.status(InvitationStatus::Draft))
        .create()
        .await?;
    update!(outside { theme: "emerald" }).await?;
    let ready = Invitation::factory()
        .for_(Invitation::user, &owner)
        .with_package("basic")
        .state(|invitation, _| invitation.status(InvitationStatus::Draft))
        .create()
        .await?;
    let mut ended = in_state(&owner, InvitationStatus::Published, true).await?;
    update!(ended {
        expires_at: Some(laravel::now().timestamp())
    })
    .await?;
    app.travel(1.hour());

    let response = app.get("/dashboard").acting_as(&owner).await;
    let list = response.assert_inertia();
    list.has_count("invitations", 3);
    for (index, (invitation, next)) in [(&ended, "renew"), (&ready, "publish"), (&outside, "theme")]
        .into_iter()
        .enumerate()
    {
        list.equals(&format!("invitations.{index}.slug"), invitation.slug.as_str())
            .equals(&format!("invitations.{index}.next"), next);
    }
    list.equals("invitations.0.state", "expired");

    // Once the wedding day is over, a published card keeps the guests' wishes instead of sharing.
    let after_the_day = in_state(&owner, InvitationStatus::Published, true).await?;
    app.travel(200.days());
    app.get("/dashboard")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("invitations.0.slug", after_the_day.slug.as_str())
        .equals("invitations.0.state", "published")
        .equals("invitations.0.next", "keepsake");

    Ok(())
}

/// The list links each card at its version, which the owner's browser keeps; any other link to it, as the builder's
/// after each change, is never kept.
#[laravel::test]
async fn the_owners_browser_keeps_a_card_at_its_version_alone(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let version = ShareCard::current(&invitation).await?.version;

    app.get(dashboard(&invitation, &format!("/share-card?v={version}")))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_header("cache-control", "private, max-age=31536000, immutable");
    for link in ["/share-card", "/share-card?v=older", "/share-card?theme=burgundy"] {
        app.get(dashboard(&invitation, link))
            .acting_as(&owner)
            .await
            .assert_ok()
            .assert_header("cache-control", "private, no-store");
    }
    let stranger = User::factory().create().await?;
    app.get(dashboard(&invitation, &format!("/share-card?v={version}")))
        .acting_as(&stranger)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn a_change_moves_the_cards_last_change(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let invitation = Invitation::factory().for_(Invitation::user, &owner).create().await?;

    app.travel(3.days());
    app.patch(dashboard(&invitation, "/theme"))
        .acting_as(&owner)
        .form([("theme", "emerald")])
        .await
        .assert_redirect();
    let changed = Invitation::find_or_fail(invitation.id).await?;
    assert!(changed.updated_at > invitation.updated_at);

    app.get("/dashboard")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("invitations.0.updated_at", changed.updated_at.to_string());

    Ok(())
}

#[laravel::test]
async fn a_new_customer_is_welcomed_to_an_empty_dashboard(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;
    Invitation::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&customer)
        .await
        .assert_inertia()
        .component("Dashboard/Invitations")
        .has_count("invitations", 0)
        .equals("customer", &customer.name);

    Ok(())
}

#[laravel::test]
async fn the_owner_sees_every_wish_and_can_filter_them(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    Wish::factory().for_(Wish::invitation, &invitation).create().await?;
    let approved = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .approved()
        .create()
        .await?;

    app.get(dashboard(&invitation, "/wishes"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Dashboard/Wishes")
        .equals("invitation.slug", &invitation.slug)
        .has_count("wishes.data", 2)
        .equals("counts.all", 2)
        .equals("counts.pending", 1)
        .equals("counts.approved", 1)
        .equals("status", json!(null));

    app.get(dashboard(&invitation, "/wishes?status=approved"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("wishes.data", 1)
        .equals("wishes.data.0.message", &approved.message)
        .equals("status", "approved");

    Ok(())
}

#[laravel::test]
async fn the_owner_can_approve_and_delete_wishes(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let wish = Wish::factory().for_(Wish::invitation, &invitation).create().await?;

    app.patch(dashboard(&invitation, &format!("/wishes/{}", wish.id)))
        .acting_as(&owner)
        .form([("status", "approved")])
        .await;

    assert_eq!(Wish::find_or_fail(wish.id).await?.status, WishStatus::Approved);

    app.delete(dashboard(&invitation, &format!("/wishes/{}", wish.id)))
        .acting_as(&owner)
        .await;

    assert!(Wish::find(wish.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn guests_cannot_moderate_wishes(app: Application) -> laravel::Result<()> {
    let wish = Wish::factory().create().await?;
    let invitation = Invitation::find_or_fail(wish.invitation_id).await?;

    app.patch(dashboard(&invitation, &format!("/wishes/{}", wish.id)))
        .form([("status", "approved")])
        .await;
    app.delete(dashboard(&invitation, &format!("/wishes/{}", wish.id)))
        .await;

    assert_eq!(Wish::find_or_fail(wish.id).await?.status, WishStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn dashboard_pages_have_no_link_preview_and_are_not_indexed(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_see(r#"<meta name="robots" content="noindex, nofollow">"#)
        .assert_dont_see("og:image");
}

/// The themes' typefaces come from Google Fonts only on the pages that draw a theme, the guests' page and the preview,
/// each reached by a full load; the platform's own pages draw with the faces served with the app.
#[laravel::test]
async fn the_themes_faces_are_linked_only_where_a_theme_is_drawn(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    const FONTS: &str = "fonts.googleapis.com";

    app.get(at(&invitation, "/")).await.assert_ok().assert_see(FONTS);
    app.get(dashboard(&invitation, "/preview"))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see(FONTS);

    app.get("/login").await.assert_ok().assert_dont_see(FONTS);
    let newcomer = User::factory().create().await?;
    app.get("/dashboard")
        .acting_as(&newcomer)
        .await
        .assert_ok()
        .assert_dont_see(FONTS);
    for path in ["/dashboard/invitations/create", "/account"] {
        app.get(path).acting_as(&owner).await.assert_ok().assert_dont_see(FONTS);
    }
    for path in ["/overview", "/wishes", "/rsvps", "/edit", "/package", "/settings"] {
        app.get(dashboard(&invitation, path))
            .acting_as(&owner)
            .await
            .assert_ok()
            .assert_dont_see(FONTS);
    }

    Ok(())
}

/// Signing in follows the page asked for with an Inertia visit, which doesn't draw the root view again, so the
/// preview answers one with a full load: the page it comes from, the sign-in, links none of the themes' faces.
#[laravel::test]
async fn an_inertia_visit_to_the_preview_becomes_a_full_load(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let preview = dashboard(&invitation, "/preview?theme=gold");

    let page = app.get(&preview).acting_as(&owner).await;
    page.assert_ok().assert_see("fonts.googleapis.com");
    let version = asset_version(&page.text());

    app.get(&preview)
        .acting_as(&owner)
        .header("x-inertia", "true")
        .header("x-inertia-version", version.as_str())
        .await
        .assert_status(409)
        .assert_header_contains("x-inertia-location", &preview);

    // The guests' page is reached by a visit only from itself, once a wish or an answer is sent, and keeps it.
    app.get(at(&invitation, "/"))
        .header("x-inertia", "true")
        .header("x-inertia-version", version.as_str())
        .await
        .assert_ok()
        .assert_inertia()
        .component("Invitation");

    Ok(())
}

fn asset_version(html: &str) -> String {
    let start = html.find(r#""version":""#).expect("the page names its asset version") + r#""version":""#.len();
    html[start..][..html[start..].find('"').expect("the version closes")].to_string()
}

/// Every page of the dashboard has the header with the customer's name.
#[laravel::test]
async fn the_dashboards_pages_name_the_customer(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let newcomer = User::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&newcomer)
        .await
        .assert_inertia()
        .equals("customer", newcomer.name.as_str());
    app.get("/dashboard/invitations/create")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("customer", owner.name.as_str());
    for path in ["/overview", "/wishes", "/rsvps", "/edit", "/package", "/settings"] {
        app.get(dashboard(&invitation, path))
            .acting_as(&owner)
            .await
            .assert_inertia()
            .equals("customer", owner.name.as_str());
    }

    Ok(())
}

#[laravel::test]
async fn private_messages_are_listed_apart_from_those_to_moderate(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    Wish::factory().for_(Wish::invitation, &invitation).create().await?;
    let private = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_private_message()
        .create()
        .await?;

    app.get(dashboard(&invitation, "/wishes"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("wishes.data", 2)
        .equals("counts.pending", 1)
        .equals("counts.private", 1);

    app.get(dashboard(&invitation, "/wishes?status=pending"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("wishes.data", 1);

    app.get(dashboard(&invitation, "/wishes?private=true"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("wishes.data", 1)
        .equals("wishes.data.0.message", &private.message)
        .equals("private", true);

    Ok(())
}

/// An invitation of `owner`'s in `status`, with the placeholder's details applied or none applied yet.
async fn in_state(owner: &User, status: InvitationStatus, applied: bool) -> laravel::Result<Invitation> {
    let mut invitation = Invitation::factory()
        .for_(Invitation::user, owner)
        .state(move |invitation, _| invitation.status(status))
        .create()
        .await?;
    if !applied {
        update!(invitation { details: None }).await?;
    }

    Ok(invitation)
}

#[laravel::test]
async fn the_bare_address_opens_the_tab_the_state_calls_for(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let new = Invitation::create_for(&owner, "a-new-draft").await?;

    for (invitation, tab) in [
        (new, "/edit"),
        (in_state(&owner, InvitationStatus::Draft, true).await?, "/overview"),
        (in_state(&owner, InvitationStatus::Unpublished, false).await?, "/edit"),
        (in_state(&owner, InvitationStatus::Published, true).await?, "/overview"),
        (
            in_state(&owner, InvitationStatus::Unpublished, true).await?,
            "/overview",
        ),
        (in_state(&owner, InvitationStatus::Archived, true).await?, "/overview"),
        (in_state(&owner, InvitationStatus::Archived, false).await?, "/overview"),
    ] {
        app.get(dashboard(&invitation, ""))
            .acting_as(&owner)
            .await
            .assert_redirect_to(dashboard(&invitation, tab));
    }

    // Once the wedding day is over, whatever the state, it opens on the guests' wishes.
    let published = in_state(&owner, InvitationStatus::Published, true).await?;
    let unpublished = in_state(&owner, InvitationStatus::Unpublished, true).await?;
    let archived = in_state(&owner, InvitationStatus::Archived, true).await?;
    let never_applied = in_state(&owner, InvitationStatus::Draft, false).await?;
    app.travel(200.days());
    for (invitation, tab) in [
        (&published, "/wishes"),
        (&unpublished, "/wishes"),
        (&archived, "/wishes"),
        (&never_applied, "/edit"),
    ] {
        app.get(dashboard(invitation, ""))
            .acting_as(&owner)
            .await
            .assert_redirect_to(dashboard(invitation, tab));
    }

    Ok(())
}

#[laravel::test]
async fn old_links_to_the_wishes_land_on_the_guests_tab(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    app.get(dashboard(&invitation, "?status=pending&q=Mabrouk&page=2"))
        .acting_as(&owner)
        .await
        .assert_redirect_to(dashboard(&invitation, "/wishes?status=pending&q=Mabrouk&page=2"));
    app.get(dashboard(&invitation, "/?with_media=true"))
        .acting_as(&owner)
        .await
        .assert_redirect_to(dashboard(&invitation, "/wishes?with_media=true"));

    Ok(())
}

#[laravel::test]
async fn every_tab_is_its_owners_alone(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let stranger = User::factory().create().await?;

    for (tab, component) in [
        ("/overview", "Dashboard/Overview"),
        ("/edit", "Dashboard/Builder"),
        ("/wishes", "Dashboard/Wishes"),
        ("/rsvps", "Dashboard/Rsvps"),
        ("/package", "Dashboard/Package"),
        ("/settings", "Dashboard/Settings"),
    ] {
        app.get(dashboard(&invitation, tab))
            .acting_as(&owner)
            .await
            .assert_inertia()
            .component(component)
            .equals("invitation.slug", invitation.slug.as_str())
            .equals("customer", owner.name.as_str());
        app.get(dashboard(&invitation, tab))
            .acting_as(&stranger)
            .await
            .assert_forbidden();
        app.get(dashboard(&invitation, tab)).await.assert_redirect_to("/login");
    }
    app.get(dashboard(&invitation, ""))
        .acting_as(&stranger)
        .await
        .assert_forbidden();
    app.get(dashboard(&invitation, "")).await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn each_action_lands_on_its_tab_with_its_notice(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().with_package("basic").create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let wish = Wish::factory().for_(Wish::invitation, &invitation).create().await?;

    // Taking it offline and publishing it again, from wherever, land on the Overview.
    app.delete(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/edit"))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Dashboard/Overview")
        .flash("state", "unpublished");
    app.post(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/edit"))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Dashboard/Overview")
        .flash("state", "published");

    // Archiving and restoring land on Settings.
    app.post(dashboard(&invitation, "/archive"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/overview"))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Dashboard/Settings")
        .flash("state", "archived");
    app.delete(dashboard(&invitation, "/archive"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/overview"))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Dashboard/Settings")
        .equals("invitation.state", "unpublished")
        .flash("state", "restored");

    // A wish's moderation stays on the guests' list it was made from.
    let list = dashboard(&invitation, "/wishes?status=pending");
    app.patch(dashboard(&invitation, &format!("/wishes/{}", wish.id)))
        .acting_as(&owner)
        .from(&list)
        .form([("status", "approved")])
        .await
        .assert_redirect_to(&list);

    // So does a changed address, under its new name.
    app.patch(dashboard(&invitation, "/slug"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/settings"))
        .form([("slug", "a-new-address")])
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Dashboard/Settings")
        .equals("invitation.slug", "a-new-address")
        .flash("address", "changed");

    Ok(())
}

#[laravel::test]
async fn the_overview_names_the_next_step(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    let new = Invitation::create_for(&owner, "a-new-draft").await?;
    let unpaid = in_state(&owner, InvitationStatus::Draft, true).await?;
    let ready = Invitation::factory()
        .for_(Invitation::user, &owner)
        .with_package("basic")
        .state(|invitation, _| invitation.status(InvitationStatus::Draft))
        .create()
        .await?;
    let published = in_state(&owner, InvitationStatus::Published, true).await?;
    let awaited = in_state(&owner, InvitationStatus::Published, true).await?;
    Wish::factory().for_(Wish::invitation, &awaited).create().await?;
    let archived = in_state(&owner, InvitationStatus::Archived, true).await?;

    for (invitation, step) in [
        (&new, "details"),
        (&unpaid, "package"),
        (&ready, "publish"),
        (&published, "share"),
        (&awaited, "wishes"),
        (&archived, "restore"),
    ] {
        app.get(dashboard(invitation, "/overview"))
            .acting_as(&owner)
            .await
            .assert_inertia()
            .equals("next_step", step);
    }

    // Once the wedding day is over, sharing gives way to keeping the guests' wishes.
    let after_the_day = in_state(&owner, InvitationStatus::Published, true).await?;
    app.travel(200.days());
    for (invitation, step) in [(&after_the_day, "keepsake"), (&awaited, "wishes")] {
        app.get(dashboard(invitation, "/overview"))
            .acting_as(&owner)
            .await
            .assert_inertia()
            .equals("next_step", step);
    }

    let mut ended = in_state(&owner, InvitationStatus::Published, true).await?;
    update!(ended {
        expires_at: Some(laravel::now().timestamp())
    })
    .await?;
    app.travel(1.hour());
    app.get(dashboard(&ended, "/overview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("invitation.state", "expired")
        .equals("next_step", "renew");

    Ok(())
}

#[laravel::test]
async fn a_refused_action_shows_why_on_the_tab_it_was_made_from(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().with_package("basic").create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let neighbour = Invitation::factory().create().await?;

    app.post(dashboard(&invitation, "/archive"))
        .acting_as(&owner)
        .await
        .assert_redirect_to(dashboard(&invitation, "/settings"));
    app.post(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/overview"))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Dashboard/Overview")
        .equals("errors.publication", "archived");
    app.post(dashboard(&invitation, "/archive"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/settings"))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Dashboard/Settings")
        .equals("errors.publication", "archived");
    app.patch(dashboard(&invitation, "/slug"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/settings"))
        .form([("slug", neighbour.slug.as_str())])
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Dashboard/Settings")
        .equals("errors.slug", "taken");

    Ok(())
}

#[laravel::test]
async fn the_owners_old_links_follow_the_invitation_to_its_new_address(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.slug("before-the-move"))
        .create()
        .await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    app.patch(dashboard(&invitation, "/slug"))
        .acting_as(&owner)
        .form([("slug", "after-the-move")])
        .await
        .assert_redirect();

    for path in ["", "/settings", "/wishes?status=pending&q=Mabrouk", "/rsvps"] {
        app.get(format!("/dashboard/invitations/before-the-move{path}"))
            .acting_as(&owner)
            .await
            .assert_redirect_to(format!("/dashboard/invitations/after-the-move{path}"));
    }
    app.get("/dashboard/invitations/before-the-move/settings")
        .acting_as(&owner)
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Dashboard/Settings")
        .equals("invitation.slug", "after-the-move");
    // Only reads follow; a form sent to the old address changes nothing.
    app.post("/dashboard/invitations/before-the-move/archive")
        .acting_as(&owner)
        .await
        .assert_not_found();

    Ok(())
}
