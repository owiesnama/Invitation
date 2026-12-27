use app::models::User;
use laravel::model::update;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};

/// Signs in through the form, as a browser does, and returns the response that set the session cookie.
async fn signed_in(app: &Application, owner: &User) -> TestResponse {
    let response = app
        .post("/login")
        .form([("email", owner.email.as_str()), ("password", "password")])
        .await;
    response.assert_authenticated_as(owner);

    response
}

/// The browser leaves the `Lax` session cookie off another site's post, so a forged sign-out carries no cookies.
fn forged_sign_out(app: &Application) -> TestRequest {
    app.post("/session").form([("_method", "DELETE")])
}

#[laravel::test]
async fn another_sites_form_cannot_sign_the_user_out(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let session = signed_in(&app, &owner).await;

    forged_sign_out(&app)
        .header("sec-fetch-site", "cross-site")
        .header("origin", "https://elsewhere.example")
        .await
        .assert_forbidden()
        .assert_header_missing("set-cookie")
        .assert_header_missing("x-csrf-error");
    app.delete("/session")
        .header("sec-fetch-site", "cross-site")
        .await
        .assert_forbidden()
        .assert_header_missing("set-cookie")
        .assert_header_missing("x-csrf-error");

    app.get("/dashboard")
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Dashboard/Invitations");

    Ok(())
}

#[laravel::test]
async fn browsers_without_fetch_metadata_are_judged_by_their_origin(app: Application) -> laravel::Result<()> {
    // An empty header stands for none: the test client always sends one.
    // The last two are this platform's hosts over another scheme, which browsers count as another site.
    for origin in [
        "https://elsewhere.example",
        "http://localhost.example:8000",
        "null",
        "not a url",
        "https://localhost:8000",
        "https://owies-israa.localhost:8000",
    ] {
        forged_sign_out(&app)
            .header("sec-fetch-site", "")
            .header("origin", origin)
            .await
            .assert_forbidden()
            .assert_header_missing("set-cookie")
            .assert_header_missing("x-csrf-error");
    }

    // The platform's own pages and its invitations' subdomains go on to the token check.
    for origin in ["http://localhost:8000", "http://owies-israa.localhost:8000"] {
        forged_sign_out(&app)
            .header("sec-fetch-site", "")
            .header("origin", origin)
            .await
            .assert_forbidden()
            .assert_header("x-csrf-error", "token-mismatch");
    }

    // So does a write with neither header, which no browser sends.
    forged_sign_out(&app)
        .header("sec-fetch-site", "")
        .await
        .assert_forbidden()
        .assert_header("x-csrf-error", "token-mismatch");

    Ok(())
}

#[laravel::test]
async fn writes_from_an_invitations_subdomain_need_the_token(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let session = signed_in(&app, &owner).await;

    // Same-site requests carry the session cookie, so the refusal keeps the user signed in.
    app.delete("/session")
        .header("sec-fetch-site", "same-site")
        .header("origin", "http://owies-israa.localhost:8000")
        .with_cookies_from(&session)
        .await
        .assert_forbidden()
        .assert_header("x-csrf-error", "token-mismatch");

    app.get("/dashboard")
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Dashboard/Invitations");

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

#[laravel::test]
async fn guesses_from_many_addresses_slow_down_together(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let wrong = [("email", owner.email.as_str()), ("password", "wrong")];
    let right = [("email", owner.email.as_str()), ("password", "password")];
    let known_device = signed_in(&app, &owner)
        .await
        .cookie("known_device")
        .expect("signing in marks the browser");

    for address in 1..=20 {
        app.post("/login")
            .with_ip([203, 0, 113, address])
            .form(wrong)
            .await
            .assert_redirect();
    }

    app.post("/login")
        .with_ip([198, 51, 100, 4])
        .form(right)
        .await
        .assert_too_many_requests();

    // A browser the owner signed in with before still gets in.
    app.post("/login")
        .with_ip([198, 51, 100, 4])
        .cookie("known_device", &known_device)
        .form(right)
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&owner)
        .assert_cookie("known_device", &known_device);

    // Signing in clears the guesses for everyone.
    app.post("/login")
        .with_ip([198, 51, 100, 5])
        .form(right)
        .await
        .assert_authenticated_as(&owner);

    Ok(())
}

#[laravel::test]
async fn a_device_known_for_another_account_is_not_exempt(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let someone_else = User::factory().create().await?;
    let their_device = signed_in(&app, &someone_else)
        .await
        .cookie("known_device")
        .expect("signing in marks the browser");
    let wrong = [("email", owner.email.as_str()), ("password", "wrong")];

    for address in 1..=20 {
        app.post("/login")
            .with_ip([203, 0, 113, address])
            .form(wrong)
            .await
            .assert_redirect();
    }

    app.post("/login")
        .with_ip([198, 51, 100, 4])
        .cookie("known_device", &their_device)
        .form([("email", owner.email.as_str()), ("password", "password")])
        .await
        .assert_too_many_requests();

    Ok(())
}

fn on_https() -> Application {
    app::testing::configure()
        .with_env("SESSION_SECURE_COOKIE", "true")
        .create()
}

/// The `Set-Cookie` header for the known-device cookie, exactly as the browser receives it.
fn known_device_header(response: &TestResponse) -> String {
    response
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|value| value.to_str().ok())
        .find(|value| value.starts_with("known_device="))
        .expect("the sign-in sets the known-device cookie")
        .to_string()
}

#[laravel::test(app = on_https)]
async fn the_known_device_cookie_is_sealed_and_stays_on_the_platform(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let header = known_device_header(&signed_in(&app, &owner).await);
    let attributes = header.to_ascii_lowercase();

    assert!(!header.contains(&owner.email), "the cookie shows the email: {header}");
    assert!(attributes.contains("; httponly"), "scripts can read it: {header}");
    assert!(attributes.contains("; secure"), "it travels over plain HTTP: {header}");
    assert!(attributes.contains("; samesite=lax"), "{header}");
    assert!(
        !attributes.contains("; domain="),
        "invitation subdomains receive it: {header}"
    );
    assert!(
        attributes.contains(&format!("; max-age={}", 90 * 24 * 60 * 60)),
        "{header}"
    );

    Ok(())
}

#[laravel::test]
async fn a_forged_or_altered_known_device_cookie_is_ignored(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let header = known_device_header(&signed_in(&app, &owner).await);
    let sealed = header["known_device=".len()..].split(';').next().unwrap_or_default();
    let mut altered = sealed.to_string();
    let last = altered.pop().expect("the cookie has a value");
    altered.push(if last == 'A' { 'B' } else { 'A' });

    for address in 1..=20 {
        app.post("/login")
            .with_ip([203, 0, 113, address])
            .form([("email", owner.email.as_str()), ("password", "wrong")])
            .await
            .assert_redirect();
    }

    // Raw cookie headers, bypassing the test client's encryption, as a browser that someone edited would send.
    for cookie in [
        format!("known_device={}", owner.email),
        format!("known_device={altered}"),
    ] {
        app.post("/login")
            .with_ip([198, 51, 100, 4])
            .header("cookie", cookie)
            .form([("email", owner.email.as_str()), ("password", "password")])
            .await
            .assert_too_many_requests();
    }

    // The sealed value the platform set still works.
    app.post("/login")
        .with_ip([198, 51, 100, 4])
        .header("cookie", format!("known_device={sealed}"))
        .form([("email", owner.email.as_str()), ("password", "password")])
        .await
        .assert_authenticated_as(&owner);

    Ok(())
}

#[laravel::test]
async fn a_new_password_ends_every_known_device(app: Application) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    let known_device = signed_in(&app, &owner)
        .await
        .cookie("known_device")
        .expect("signing in marks the browser");

    update!(owner {
        password: "a whole new secret"
    })
    .await?;
    for address in 1..=20 {
        app.post("/login")
            .with_ip([203, 0, 113, address])
            .form([("email", owner.email.as_str()), ("password", "wrong")])
            .await
            .assert_redirect();
    }

    app.post("/login")
        .with_ip([198, 51, 100, 4])
        .cookie("known_device", &known_device)
        .form([("email", owner.email.as_str()), ("password", "a whole new secret")])
        .await
        .assert_too_many_requests();

    Ok(())
}
