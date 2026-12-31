use app::models::{Invitation, User, Wish, WishStatus};
use app::testing::{at, dashboard};
use laravel::testing::prelude::*;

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
async fn the_dashboard_opens_the_only_invitation_or_lists_several(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let first = Invitation::factory().for_(Invitation::user, &owner).create().await?;

    app.get("/dashboard")
        .acting_as(&owner)
        .await
        .assert_redirect_to(dashboard(&first, ""));

    let second = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    Invitation::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Dashboard/Invitations")
        .has_count("invitations", 2)
        .equals("invitations.0.slug", &second.slug)
        .equals("invitations.0.url", at(&second, ""))
        .equals("invitations.0.groom", "اسم العريس")
        .equals("invitations.1.slug", &first.slug);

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

    app.get(dashboard(&invitation, ""))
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

    app.get(dashboard(&invitation, "?status=approved"))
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
    // With one invitation, the list opens it; a new customer's shows.
    let newcomer = User::factory().create().await?;
    app.get("/dashboard")
        .acting_as(&newcomer)
        .await
        .assert_ok()
        .assert_dont_see(FONTS);
    for path in ["/dashboard/invitations/create", "/account"] {
        app.get(path).acting_as(&owner).await.assert_ok().assert_dont_see(FONTS);
    }
    for path in ["", "/rsvps", "/edit"] {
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
    for path in ["", "/rsvps", "/edit"] {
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

    app.get(dashboard(&invitation, ""))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("wishes.data", 2)
        .equals("counts.pending", 1)
        .equals("counts.private", 1);

    app.get(dashboard(&invitation, "?status=pending"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("wishes.data", 1);

    app.get(dashboard(&invitation, "?private=true"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("wishes.data", 1)
        .equals("wishes.data.0.message", &private.message)
        .equals("private", true);

    Ok(())
}
