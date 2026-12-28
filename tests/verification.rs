use app::mail::VerifyYourEmail;
use app::models::{Invitation, User};
use app::testing::dashboard;
use laravel::mail;
use laravel::model::update;
use laravel::testing::prelude::*;

/// The link in the last verification email.
fn emailed_link(mail: &mail::MailFake) -> String {
    let emails = mail.queued::<VerifyYourEmail>();

    emails
        .last()
        .expect("a verification email was sent")
        .mailable()
        .url
        .clone()
}

#[laravel::test]
async fn the_emailed_link_confirms_the_address(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/verify-email").acting_as(&user).await.assert_redirect();
    app.get(emailed_link(&mail))
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    let user = User::find(user.id).await?.expect("the account remains");
    assert!(user.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn an_unconfirmed_account_reaches_only_the_notice_and_sign_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;
    let invitation = Invitation::factory().for_(Invitation::user, &user).create().await?;

    for path in [
        "/dashboard".to_string(),
        dashboard(&invitation, "/"),
        dashboard(&invitation, "/theme"),
        dashboard(&invitation, "/edit"),
    ] {
        app.get(&path)
            .acting_as(&user)
            .await
            .assert_redirect_to("/verify-email");
    }
    app.patch(dashboard(&invitation, "/theme"))
        .acting_as(&user)
        .form([("theme", "gold")])
        .await
        .assert_redirect_to("/verify-email");

    app.get("/verify-email")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("VerifyEmail")
        .equals("email", &user.email);
    app.delete("/session")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_confirmed_account_is_sent_on_from_the_notice(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.get("/verify-email")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");
    app.post("/verify-email")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");
    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn a_bad_link_leads_back_to_the_notice(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let mut user = User::factory().unverified().create().await?;
    let someone_else = User::factory().unverified().create().await?;

    app.post("/verify-email").acting_as(&user).await;
    let link = emailed_link(&mail);

    let altered = link.replacen("signature=", "signature=0", 1);
    app.get(&altered)
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email")
        .assert_session_has("status", "verification-invalid");

    app.get(&link)
        .acting_as(&someone_else)
        .await
        .assert_redirect_to("/verify-email")
        .assert_session_has("status", "verification-invalid");

    update!(user {
        email: "new-address@example.com"
    })
    .await?;
    app.get(&link)
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email")
        .assert_session_has("status", "verification-invalid");

    for account in [user.id, someone_else.id] {
        let account = User::find(account).await?.expect("the account remains");
        assert!(account.email_verified_at.is_none());
    }

    Ok(())
}

#[laravel::test]
async fn an_expired_link_leads_back_to_the_notice(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/verify-email").acting_as(&user).await;
    let link = emailed_link(&mail);

    app.travel(61.minutes());
    app.get(&link)
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email")
        .assert_session_has("status", "verification-invalid");

    Ok(())
}

#[laravel::test]
async fn a_guest_opening_the_link_signs_in_first(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/verify-email").acting_as(&user).await;

    app.get(emailed_link(&mail)).await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn new_links_are_limited_to_six_a_minute(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    for _ in 0..6 {
        app.post("/verify-email").acting_as(&user).await.assert_redirect();
    }
    app.post("/verify-email")
        .acting_as(&user)
        .await
        .assert_too_many_requests();
    mail.assert_queued_times::<VerifyYourEmail>(6);

    Ok(())
}

#[laravel::test]
async fn the_email_speaks_arabic_first_and_english_too(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/verify-email").acting_as(&user).await;

    mail.assert_queued_where::<VerifyYourEmail>(|queued| {
        let html = queued.html().unwrap_or_default();
        queued.subject().starts_with("تأكيد بريدك الإلكتروني")
            && html.find("تأكيد البريد الإلكتروني") < html.find("Confirm email address")
            && html.contains(&user.name)
    });

    Ok(())
}
