use app::models::{User, Wish, WishStatus};
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/admin").await.assert_redirect_to("/admin/login");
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
    let pending = Wish::factory().create().await?;
    let approved = Wish::factory().approved().create().await?;

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see(&pending.message)
        .assert_see(&approved.message);

    app.get("/admin?status=approved")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see(&approved.message)
        .assert_dont_see(&pending.message);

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
