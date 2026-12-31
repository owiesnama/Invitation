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
