use app::models::{User, Wish, WishStatus};
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/admin").await.assert_redirect_to("/admin/login");
    app.get("/admin/login").await.assert_inertia().component("Admin/Login");
}

#[laravel::test]
async fn an_admin_can_sign_in(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.post("/admin/login")
        .form([("email", admin.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/admin")
        .assert_authenticated_as(&admin);

    app.post("/admin/login")
        .from("/admin/login")
        .form([("email", admin.email.as_str()), ("password", "wrong")])
        .await
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_admin_sees_every_wish_and_can_filter_them(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    Wish::factory().create().await?;
    let approved = Wish::factory().approved().create().await?;

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Wishes")
        .has_count("wishes", 2)
        .equals("counts.all", 2)
        .equals("counts.pending", 1)
        .equals("counts.approved", 1)
        .equals("status", json!(null));

    app.get("/admin?status=approved")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("wishes", 1)
        .equals("wishes.0.message", &approved.message)
        .equals("status", "approved");

    Ok(())
}

#[laravel::test]
async fn the_admin_can_approve_and_delete_wishes(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let wish = Wish::factory().create().await?;

    app.patch(format!("/admin/wishes/{}", wish.id))
        .acting_as(&admin)
        .form([("status", "approved")])
        .await;

    assert_eq!(Wish::find_or_fail(wish.id).await?.status, WishStatus::Approved);

    app.delete(format!("/admin/wishes/{}", wish.id)).acting_as(&admin).await;

    assert!(Wish::find(wish.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn guests_cannot_moderate_wishes(app: Application) -> laravel::Result<()> {
    let wish = Wish::factory().create().await?;

    app.patch(format!("/admin/wishes/{}", wish.id))
        .form([("status", "approved")])
        .await;
    app.delete(format!("/admin/wishes/{}", wish.id)).await;

    assert_eq!(Wish::find_or_fail(wish.id).await?.status, WishStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn admin_pages_have_no_link_preview_and_are_not_indexed(app: Application) {
    app.get("/admin/login")
        .await
        .assert_ok()
        .assert_see(r#"<meta name="robots" content="noindex, nofollow">"#)
        .assert_dont_see("og:image");
}

#[laravel::test]
async fn private_messages_are_listed_apart_from_those_to_moderate(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    Wish::factory().create().await?;
    let private = Wish::factory().with_private_message().create().await?;

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("wishes", 2)
        .equals("counts.pending", 1)
        .equals("counts.private", 1);

    app.get("/admin?status=pending")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("wishes", 1);

    app.get("/admin?private=true")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("wishes", 1)
        .equals("wishes.0.message", &private.message)
        .equals("private", true);

    Ok(())
}
