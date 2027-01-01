use app::mail::VerifyYourEmail;
use app::models::{Invitation, Rsvp, User, Wish};
use app::testing::{at, dashboard};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::{db, mail, storage};

async fn signed_in(app: &Application, user: &User) -> TestResponse {
    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    response.assert_authenticated_as(user);

    response
}

#[laravel::test]
async fn the_account_page_opens_before_the_address_is_confirmed(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/account")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Account")
        .equals("email", &user.email)
        .equals("verified", false)
        .equals("can_delete", true);
    app.get("/account").await.assert_redirect_to("/login");

    Ok(())
}

/// The profile, security, packages and, last, deleting the account: one page whose forms keep their own routes, each
/// tested below.
#[laravel::test]
async fn the_account_page_is_in_sections_with_the_dashboards_header(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;
    let older = Invitation::factory().for_(Invitation::user, &customer).create().await?;
    let newer = Invitation::factory().for_(Invitation::user, &customer).create().await?;
    let someone_elses = Invitation::factory().create().await?;

    let response = app.get("/account").acting_as(&customer).await;
    response
        .assert_inertia()
        .component("Account")
        .equals("customer", customer.name.as_str())
        .has_count("invitations", 2)
        .equals("invitations.0.slug", newer.slug.as_str())
        .equals("invitations.1.slug", older.slug.as_str())
        .equals("can_delete", true);
    assert!(!response.text().contains(&someone_elses.slug));

    // Before the address is confirmed the dashboard doesn't open, and an administrator's is the administration: both
    // keep the page's own links, and neither has packages to link to.
    let unconfirmed = User::factory().unverified().create().await?;
    // Its Package tabs would only send it to confirm its address, so the page links none.
    Invitation::factory()
        .for_(Invitation::user, &unconfirmed)
        .create()
        .await?;
    let admin = User::factory().admin().create().await?;
    for user in [&unconfirmed, &admin] {
        app.get("/account")
            .acting_as(user)
            .await
            .assert_inertia()
            .equals("customer", json!(null))
            .has_count("invitations", 0);
    }

    Ok(())
}

#[laravel::test]
async fn the_name_changes(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/account/profile")
        .acting_as(&user)
        .from("/account")
        .form([("name", "Israa Ahmed")])
        .await
        .assert_redirect_to("/account")
        .assert_session_has("status", "profile-updated");

    assert_eq!(
        User::find(user.id).await?.expect("the account remains").name,
        "Israa Ahmed"
    );

    Ok(())
}

#[laravel::test]
async fn a_new_address_needs_the_password_and_a_fresh_confirmation(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;
    app.post("/verify-email").acting_as(&user).await;
    let old_link = mail.queued::<VerifyYourEmail>()[0].mailable().url.clone();
    let mut user = User::find(user.id).await?.expect("the account remains");
    laravel::model::update!(user {
        email_verified_at: laravel::now()
    })
    .await?;

    app.patch("/account/email")
        .acting_as(&user)
        .from("/account")
        .form([("email", "new@example.com"), ("current_password", "wrong")])
        .await
        .assert_redirect_back_with_errors(&["current_password"]);

    app.patch("/account/email")
        .acting_as(&user)
        .from("/account")
        .form([("email", "New@Example.com"), ("current_password", "password")])
        .await
        .assert_redirect_to("/account")
        .assert_session_has("status", "email-updated");

    let user = User::find(user.id).await?.expect("the account remains");
    assert_eq!(user.email, "new@example.com");
    assert!(user.email_verified_at.is_none());
    mail.assert_queued_where::<VerifyYourEmail>(|queued| queued.has_to("new@example.com"));

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email");
    app.get(&old_link)
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email")
        .assert_session_has("status", "verification-invalid");

    Ok(())
}

#[laravel::test]
async fn an_address_another_account_has_is_refused(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.patch("/account/email")
        .acting_as(&user)
        .from("/account")
        .form([("email", other.email.as_str()), ("current_password", "password")])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    assert_eq!(
        User::find(user.id).await?.expect("the account remains").email,
        user.email
    );

    Ok(())
}

#[laravel::test]
async fn a_new_password_signs_out_every_other_device(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let here = signed_in(&app, &user).await;
    let elsewhere = signed_in(&app, &user).await;

    app.patch("/account/password")
        .with_cookies_from(&here)
        .from("/account")
        .form([
            ("current_password", "wrong"),
            ("password", "a whole new secret"),
            ("password_confirmation", "a whole new secret"),
        ])
        .await
        .assert_redirect_back_with_errors(&["current_password"]);

    let changed = app
        .patch("/account/password")
        .with_cookies_from(&here)
        .from("/account")
        .form([
            ("current_password", "password"),
            ("password", "a whole new secret"),
            ("password_confirmation", "a whole new secret"),
        ])
        .await;
    changed
        .assert_redirect_to("/account")
        .assert_session_has("status", "password-updated")
        .assert_cookie_present("known_device");

    app.get("/account")
        .with_cookies_from(&changed)
        .await
        .assert_inertia()
        .component("Account");
    app.get("/account")
        .with_cookies_from(&elsewhere)
        .await
        .assert_redirect_to("/login");

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "a whole new secret")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn other_devices_can_be_signed_out_without_a_new_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let here = signed_in(&app, &user).await;
    let elsewhere = signed_in(&app, &user).await;
    let their_device = elsewhere.cookie("known_device").expect("signing in marks the browser");

    let ended = app
        .delete("/account/sessions")
        .with_cookies_from(&here)
        .from("/account")
        .form([("password", "password")])
        .await;
    ended
        .assert_redirect_to("/account")
        .assert_session_has("status", "other-sessions-ended");

    app.get("/account")
        .with_cookies_from(&ended)
        .await
        .assert_inertia()
        .component("Account");
    app.get("/account")
        .with_cookies_from(&elsewhere)
        .await
        .assert_redirect_to("/login");

    // The other device lost its exemption from the account-wide limit on wrong passwords too.
    for address in 1..=20 {
        app.post("/login")
            .with_ip([203, 0, 113, address])
            .form([("email", user.email.as_str()), ("password", "wrong")])
            .await;
    }
    app.post("/login")
        .with_ip([198, 51, 100, 4])
        .cookie("known_device", &their_device)
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn a_new_address_ends_the_other_known_devices(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let user = User::factory().create().await?;
    let here = signed_in(&app, &user).await;
    let their_device = signed_in(&app, &user)
        .await
        .cookie("known_device")
        .expect("signing in marks the browser");

    let changed = app
        .patch("/account/email")
        .with_cookies_from(&here)
        .from("/account")
        .form([("current_password", "password"), ("email", "new@example.com")])
        .await;
    changed.assert_session_has("status", "email-updated");
    let this_device = changed
        .cookie("known_device")
        .expect("the change marks this browser again");

    for address in 1..=20 {
        app.post("/login")
            .with_ip([203, 0, 113, address])
            .form([("email", "new@example.com"), ("password", "wrong")])
            .await;
    }
    app.post("/login")
        .with_ip([198, 51, 100, 4])
        .cookie("known_device", &their_device)
        .form([("email", "new@example.com"), ("password", "password")])
        .await
        .assert_too_many_requests();
    app.post("/login")
        .with_ip([198, 51, 100, 5])
        .cookie("known_device", &this_device)
        .form([("email", "new@example.com"), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn deleting_the_account_takes_everything_it_owns_and_nothing_else(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let invitation = Invitation::factory().for_(Invitation::user, &user).create().await?;
    storage::put(&format!("invitations/{}/wishes/photo.png", invitation.id), "a photo").await?;
    storage::put(&format!("share-cards/{}/card.jpg", invitation.id), "a card").await?;
    storage::put("wishes/legacy.png", "an older photo").await?;
    Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_photo("wishes/legacy.png")
        .create()
        .await?;
    Rsvp::factory().for_(Rsvp::invitation, &invitation).create().await?;

    let other = User::factory().create().await?;
    let theirs = Invitation::factory().for_(Invitation::user, &other).create().await?;
    storage::put(&format!("invitations/{}/wishes/photo.png", theirs.id), "their photo").await?;
    let their_wish = Wish::factory().for_(Wish::invitation, &theirs).create().await?;
    let their_rsvp = Rsvp::factory().for_(Rsvp::invitation, &theirs).create().await?;

    let session = signed_in(&app, &user).await;

    app.delete("/account")
        .with_cookies_from(&session)
        .from("/account")
        .form([("password", "password"), ("email", "someone-else@example.com")])
        .await
        .assert_redirect_back_with_errors(&["email"]);
    app.delete("/account")
        .with_cookies_from(&session)
        .from("/account")
        .form([("password", "wrong"), ("email", user.email.as_str())])
        .await
        .assert_redirect_back_with_errors(&["password"]);
    assert!(User::find(user.id).await?.is_some());

    app.delete("/account")
        .with_cookies_from(&session)
        .from("/account")
        .form([("password", "password"), ("email", user.email.to_uppercase().as_str())])
        .await
        .assert_redirect_to("/")
        .assert_session_has("status", "account-deleted")
        .assert_guest();

    assert!(User::find(user.id).await?.is_none());
    assert!(Invitation::find_by_slug(&invitation.slug).await?.is_none());
    let invitation_id = invitation.id;
    let left = db::query!("SELECT COUNT(*) FROM wishes WHERE invitation_id = {invitation_id}")
        .scalar::<i64>()
        .await?;
    assert_eq!(left, Some(0));
    let answers = db::query!("SELECT COUNT(*) FROM rsvps WHERE invitation_id = {invitation_id}")
        .scalar::<i64>()
        .await?;
    assert_eq!(answers, Some(0));
    let user_id = user.id;
    let sessions = db::query!("SELECT COUNT(*) FROM sessions WHERE user_id = {user_id}")
        .scalar::<i64>()
        .await?;
    assert_eq!(sessions, Some(0));
    disk.assert_missing(&format!("invitations/{}/wishes/photo.png", invitation.id))
        .await;
    disk.assert_missing(&format!("share-cards/{}/card.jpg", invitation.id))
        .await;
    disk.assert_missing("wishes/legacy.png").await;

    app.get("/account")
        .with_cookies_from(&session)
        .await
        .assert_redirect_to("/login");
    app.get(at(&invitation, "/")).await.assert_not_found();

    assert!(User::find(other.id).await?.is_some());
    assert!(Invitation::find_by_slug(&theirs.slug).await?.is_some());
    assert!(Wish::find(their_wish.id).await?.is_some());
    assert!(Rsvp::find(their_rsvp.id).await?.is_some());
    disk.assert_exists(&format!("invitations/{}/wishes/photo.png", theirs.id))
        .await;

    Ok(())
}

#[laravel::test]
async fn administrators_are_not_deleted_from_the_account_page(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/account")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("can_delete", false);
    app.delete("/account")
        .acting_as(&admin)
        .form([("password", "password"), ("email", admin.email.as_str())])
        .await
        .assert_forbidden();
    assert!(User::find(admin.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn one_account_gets_five_password_checks_a_minute(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..5 {
        app.delete("/account/sessions")
            .acting_as(&user)
            .from("/account")
            .form([("password", "wrong")])
            .await
            .assert_redirect_back_with_errors(&["password"]);
    }
    app.patch("/account/email")
        .acting_as(&user)
        .form([("email", "new@example.com"), ("current_password", "password")])
        .await
        .assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn the_account_pages_are_only_on_the_platform(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let user = User::factory().create().await?;

    app.get(at(&invitation, "/account"))
        .acting_as(&user)
        .await
        .assert_not_found();
    app.get(dashboard(&invitation, "/"))
        .acting_as(&user)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn an_account_that_cannot_be_deleted_keeps_everything(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let invitation = Invitation::factory().for_(Invitation::user, &user).create().await?;
    let wish = Wish::factory().for_(Wish::invitation, &invitation).create().await?;
    let session = signed_in(&app, &user).await;

    // The last step fails, after the invitations and wishes have gone inside the transaction.
    db::query!("CREATE TRIGGER keep_users BEFORE DELETE ON users BEGIN SELECT RAISE(ABORT, 'kept'); END")
        .statement()
        .await?;

    app.delete("/account")
        .with_cookies_from(&session)
        .from("/account")
        .form([("password", "password"), ("email", user.email.as_str())])
        .await
        .assert_server_error();

    assert!(User::find(user.id).await?.is_some());
    assert!(Invitation::find_by_slug(&invitation.slug).await?.is_some());
    assert!(Wish::find(wish.id).await?.is_some());

    Ok(())
}

fn with_its_own_domain() -> Application {
    app::testing::configure()
        .with_env("INVITATION_DOMAINS", "owies-israa.test=owies-israa")
        .create()
}

#[laravel::test(app = with_its_own_domain)]
async fn an_account_with_an_invitation_at_its_own_domain_is_not_deleted(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let kept = Invitation::factory()
        .for_(Invitation::user, &user)
        .state(|invitation, _| invitation.slug("owies-israa"))
        .create()
        .await?;
    let other = Invitation::factory().for_(Invitation::user, &user).create().await?;
    let wish = Wish::factory().for_(Wish::invitation, &kept).create().await?;
    let photo = format!("invitations/{}/wishes/photo.png", kept.id);
    storage::put(&photo, "a photo").await?;
    let session = signed_in(&app, &user).await;

    app.delete("/account")
        .with_cookies_from(&session)
        .from("/account")
        .form([("password", "password"), ("email", user.email.as_str())])
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.email", "kept");

    assert!(User::find(user.id).await?.is_some());
    assert!(Invitation::find(kept.id).await?.is_some());
    assert!(Invitation::find(other.id).await?.is_some());
    assert!(Wish::find(wish.id).await?.is_some());
    disk.assert_exists(&photo).await;
    app.get("/account").with_cookies_from(&session).await.assert_ok();

    Ok(())
}
