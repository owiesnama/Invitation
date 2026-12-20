use app::mail::VerifyYourEmail;
use app::models::{Invitation, Role, User};
use app::testing::at;
use laravel::mail;
use laravel::testing::prelude::*;

const ISRAA: [(&str, &str); 4] = [
    ("name", "Israa"),
    ("email", "Israa@Example.com"),
    ("password", "a long secret"),
    ("password_confirmation", "a long secret"),
];

fn with_registration_closed() -> Application {
    app::testing::configure()
        .with_env("REGISTRATION_OPEN", "false")
        .create()
}

#[laravel::test]
async fn a_person_signs_up_and_is_asked_to_confirm_their_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    app.get("/register").await.assert_inertia().component("Register");
    let response = app.post("/register").form(ISRAA).await;
    response.assert_redirect_to("/verify-email");

    let user = User::query()
        .filter(User::email.eq("israa@example.com"))
        .first()
        .await?
        .expect("the account was created");
    response.assert_authenticated_as(&user);
    assert_eq!(user.role, Role::Customer);
    assert!(user.email_verified_at.is_none());

    mail.assert_queued_times::<VerifyYourEmail>(1);
    mail.assert_queued_where::<VerifyYourEmail>(|queued| {
        queued.has_to("israa@example.com") && queued.mailable().url.starts_with("http://localhost:8000/verify-email/")
    });

    Ok(())
}

#[laravel::test]
async fn an_address_is_used_once_whatever_its_letter_case(app: Application) -> laravel::Result<()> {
    User::factory()
        .state(|user, _| user.email("israa@example.com"))
        .create()
        .await?;

    app.post("/register")
        .from("/register")
        .form(ISRAA)
        .await
        .assert_redirect_back_with_errors(&["email"]);
    assert_eq!(User::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_weak_or_unconfirmed_password_is_refused(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    for (password, confirmation) in [("short", "short"), ("a long secret", "another secret")] {
        app.post("/register")
            .from("/register")
            .form([
                ("name", "Israa"),
                ("email", "israa@example.com"),
                ("password", password),
                ("password_confirmation", confirmation),
            ])
            .await
            .assert_redirect_back_with_errors(&["password"])
            .assert_guest();
    }

    assert_eq!(User::query().count().await?, 0);
    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn nobody_signs_up_as_an_administrator(app: Application) -> laravel::Result<()> {
    let mut form = ISRAA.to_vec();
    form.push(("role", "admin"));

    app.post("/register")
        .form(form)
        .await
        .assert_redirect_to("/verify-email");

    let user = User::query().first().await?.expect("the account was created");
    assert_eq!(user.role, Role::Customer);

    Ok(())
}

#[laravel::test]
async fn signed_in_accounts_are_sent_away_from_sign_up(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/register")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");
    app.post("/register")
        .acting_as(&user)
        .form(ISRAA)
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn sign_up_is_only_on_the_platform(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;

    app.get(at(&invitation, "/register")).await.assert_not_found();
    app.get(at(&invitation, "/verify-email")).await.assert_not_found();

    Ok(())
}

#[laravel::test(app = with_registration_closed)]
async fn closed_sign_up_is_not_there(app: Application) {
    app.get("/register").await.assert_not_found();
    app.post("/register").form(ISRAA).await.assert_not_found();
    app.get("/login")
        .await
        .assert_inertia()
        .equals("registration_open", false);
}

#[laravel::test]
async fn open_sign_up_is_linked_from_the_sign_in_page(app: Application) {
    app.get("/login")
        .await
        .assert_inertia()
        .equals("registration_open", true);
}

#[laravel::test]
async fn one_address_signs_up_five_times_an_hour(app: Application) -> laravel::Result<()> {
    for number in 1..=5 {
        let email = format!("person-{number}@example.com");
        app.post("/register")
            .with_ip([203, 0, 113, 7])
            .form([
                ("name", "Someone"),
                ("email", email.as_str()),
                ("password", "a long secret"),
                ("password_confirmation", "a long secret"),
            ])
            .await
            .assert_redirect_to("/verify-email");
    }

    app.post("/register")
        .with_ip([203, 0, 113, 7])
        .form(ISRAA)
        .await
        .assert_too_many_requests();
    app.post("/register")
        .with_ip([198, 51, 100, 4])
        .form(ISRAA)
        .await
        .assert_redirect_to("/verify-email");

    Ok(())
}

#[laravel::test]
async fn the_platform_takes_a_hundred_sign_ups_a_day(app: Application) -> laravel::Result<()> {
    for number in 1..=100u8 {
        let email = format!("person-{number}@example.com");
        app.post("/register")
            .with_ip([203, 0, 113, number])
            .form([
                ("name", "Someone"),
                ("email", email.as_str()),
                ("password", "a long secret"),
                ("password_confirmation", "a long secret"),
            ])
            .await
            .assert_redirect_to("/verify-email");
    }

    app.post("/register")
        .with_ip([198, 51, 100, 4])
        .form(ISRAA)
        .await
        .assert_too_many_requests();

    Ok(())
}
