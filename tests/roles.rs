use app::models::{Invitation, Role, User};
use app::testing::dashboard;
use laravel::testing::prelude::*;

#[laravel::test]
async fn only_administrators_reach_the_admin_area(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;

    app.get("/admin").await.assert_redirect_to("/login");
    app.get("/admin").acting_as(&customer).await.assert_forbidden();
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Home")
        .equals("name", &admin.name);

    Ok(())
}

#[laravel::test]
async fn administrators_cannot_open_a_customers_invitation(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let admin = User::factory().admin().create().await?;

    app.get(dashboard(&invitation, "/"))
        .acting_as(&admin)
        .await
        .assert_forbidden();
    app.get(dashboard(&invitation, "/theme"))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn new_accounts_are_customers(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    assert_eq!(user.role, Role::Customer);
    assert!(!user.is_admin());

    Ok(())
}

#[laravel::test]
async fn the_operator_creates_verified_administrators(app: Application) -> laravel::Result<()> {
    app.command("admin:create --name=Operator --email=Ops@Example.com --password=long-enough-secret")
        .await
        .assert_successful()
        .assert_error_output_contains("Administrator `ops@example.com` created");

    let admin = User::query()
        .filter(User::email.eq("ops@example.com"))
        .first()
        .await?
        .expect("the administrator was created");
    assert_eq!(admin.role, Role::Admin);
    assert!(admin.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn the_operator_creates_verified_customers(app: Application) -> laravel::Result<()> {
    app.command("account:create --name=Israa --email=israa@example.com --password=long-enough-secret")
        .await
        .assert_successful()
        .assert_error_output_contains("Account `israa@example.com` created");

    let customer = User::query()
        .filter(User::email.eq("israa@example.com"))
        .first()
        .await?
        .expect("the account was created");
    assert_eq!(customer.role, Role::Customer);
    assert!(customer.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn an_email_is_never_used_twice(app: Application) -> laravel::Result<()> {
    let existing = User::factory().create().await?;

    app.command(&format!(
        "admin:create --name=Other --email={} --password=secret",
        existing.email
    ))
    .await
    .assert_error_output_contains("already exists");

    let accounts = User::query().count().await?;
    assert_eq!(accounts, 1);
    let unchanged = User::find(existing.id).await?.expect("the account remains");
    assert_eq!(unchanged.role, Role::Customer);

    Ok(())
}

#[laravel::test]
async fn administrators_are_never_given_an_invitation(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.command(&format!("invitation:create their-own --owner={}", admin.email))
        .await
        .assert_error_output_contains("is an administrator");

    assert!(Invitation::find_by_slug("their-own").await?.is_none());

    Ok(())
}

#[laravel::test]
async fn administrators_land_in_the_admin_area(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/login")
        .form([("email", admin.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&admin);
    app.get("/dashboard")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin");
    app.get("/login")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/dashboard");

    app.delete("/session")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}
