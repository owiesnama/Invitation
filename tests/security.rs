use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn writes_from_other_sites_are_refused_before_a_session_starts(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    for path in ["/logout", "/login", "/dashboard/invitations/anything/wishes/1"] {
        app.post(path)
            .header("sec-fetch-site", "cross-site")
            .await
            .assert_forbidden()
            .assert_header_missing("set-cookie");
    }
    app.delete("/dashboard/invitations/anything/wishes/1")
        .header("sec-fetch-site", "cross-site")
        .acting_as(&owner)
        .await
        .assert_forbidden()
        .assert_header_missing("set-cookie");

    Ok(())
}

#[laravel::test]
async fn links_from_other_sites_still_open_pages(app: Application) {
    app.get("/login")
        .header("sec-fetch-site", "cross-site")
        .await
        .assert_inertia()
        .component("Login");
}

#[laravel::test]
async fn writes_from_an_invitations_subdomain_need_the_token(app: Application) {
    app.post("/login")
        .header("sec-fetch-site", "same-site")
        .form([("email", "someone@example.com"), ("password", "password")])
        .await
        .assert_status(419);
}

#[laravel::test]
async fn sign_in_attempts_are_limited_per_address(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    // Each guess names another account, so only the limit on the address can stop them.
    for guess in 0..20 {
        let email = format!("guess-{guess}@example.com");
        app.post("/login")
            .with_ip([203, 0, 113, 7])
            .form([("email", email.as_str()), ("password", "wrong")])
            .await
            .assert_redirect();
    }
    app.post("/login")
        .with_ip([203, 0, 113, 7])
        .form([("email", owner.email.as_str()), ("password", "password")])
        .await
        .assert_too_many_requests();

    app.post("/login")
        .with_ip([198, 51, 100, 4])
        .form([("email", owner.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&owner);

    Ok(())
}

#[laravel::test]
async fn one_account_takes_five_wrong_passwords_a_minute(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    for _ in 0..5 {
        app.post("/login")
            .form([("email", owner.email.as_str()), ("password", "wrong")])
            .await
            .assert_redirect();
    }
    app.post("/login")
        .form([("email", owner.email.as_str()), ("password", "password")])
        .await
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn pages_are_encrypted_in_the_browser_history(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&owner)
        .await
        .assert_see(r#""encryptHistory":true"#);

    Ok(())
}
