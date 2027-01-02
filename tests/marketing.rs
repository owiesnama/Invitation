use app::models::{Invitation, User};
use app::testing::at;
use laravel::model::update;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

/// A made-up number: 999 is no country's code.
const NUMBER: &str = "999123456789";

fn with_sign_up_closed() -> Application {
    app::testing::configure()
        .with_envs([
            ("REGISTRATION_OPEN", "false"),
            ("SUPPORT_WHATSAPP", NUMBER),
            ("SUPPORT_EMAIL", "help@example.com"),
        ])
        .create()
}

fn with_sign_up_closed_and_no_contact() -> Application {
    app::testing::configure()
        .with_env("REGISTRATION_OPEN", "false")
        .create()
}

fn with_its_own_domain() -> Application {
    app::testing::configure()
        .with_env("INVITATION_DOMAINS", "layla-adam.test=layla-adam")
        .create()
}

/// As production was before the platform had a home page of its own.
fn sending_the_platform_home_to_an_invitation() -> Application {
    app::testing::configure()
        .with_envs([
            ("PLATFORM_HOME_INVITATION", "layla-adam"),
            ("REGISTRATION_OPEN", "false"),
        ])
        .create()
}

#[laravel::test]
async fn the_landing_page_is_in_arabic_at_its_address_and_in_english_under_en(app: Application) {
    for (path, lang, dir, title) in [
        (
            "/",
            "ar",
            "rtl",
            "مرحب · دعوات إلكترونية للزفاف وكل مناسبة، بالعربية والإنجليزية",
        ),
        (
            "/en",
            "en",
            "ltr",
            "Marhab · Arabic and English invitations for weddings and every occasion",
        ),
    ] {
        let response = app.get(path).await;
        response
            .assert_ok()
            .assert_see(&format!(r#"<html lang="{lang}" dir="{dir}">"#))
            .assert_dont_see(r#"name="robots""#);
        let html = response.text();
        for alternate in [
            r#"rel="alternate" href="http://localhost:8000/" hreflang="ar""#,
            r#"rel="alternate" href="http://localhost:8000/en" hreflang="en""#,
            r#"rel="alternate" href="http://localhost:8000/" hreflang="x-default""#,
        ] {
            assert!(html.contains(alternate), "{path} names {alternate}\n\n{html}");
        }

        response
            .assert_inertia()
            .component("Marketing/Landing")
            .equals("lang", lang)
            .equals(
                "start",
                if lang == "ar" {
                    "/start?from=landing"
                } else {
                    "/start?from=landing&lang=en"
                },
            )
            .equals("other_language", if lang == "ar" { "/en" } else { "/" });
        app.get(path)
            .await
            .assert_head()
            .title(title)
            .has("description")
            .link("canonical", &format!("http://localhost:8000{path}"))
            .missing("robots");
    }
}

#[laravel::test]
async fn an_inertia_visit_brings_the_pages_head_with_it(app: Application) -> laravel::Result<()> {
    let version = asset_version(&app.get("/en").await.text());

    app.get("/en")
        .header("x-inertia", "true")
        .header("x-inertia-version", version.as_str())
        .await
        .assert_ok()
        .assert_head()
        .title("Marhab · Arabic and English invitations for weddings and every occasion")
        .link("canonical", "http://localhost:8000/en");

    Ok(())
}

fn asset_version(html: &str) -> String {
    let start = html.find(r#""version":""#).expect("the page names its asset version") + r#""version":""#.len();
    html[start..][..html[start..].find('"').expect("the version closes")].to_string()
}

#[laravel::test]
async fn an_unknown_page_under_en_is_not_found(app: Application) {
    for path in ["/en/nothing", "/en/login", "/en/dashboard", "/en/en"] {
        app.get(path).await.assert_not_found();
    }
}

#[laravel::test]
async fn the_other_platform_pages_stay_arabic_and_out_of_search(app: Application) -> laravel::Result<()> {
    app.get("/login")
        .await
        .assert_ok()
        .assert_see(r#"<html lang="ar" dir="rtl">"#)
        .assert_see(r#"<meta name="robots" content="noindex, nofollow">"#);
    app.get("/nothing-here")
        .await
        .assert_not_found()
        .assert_see(r#"<html lang="ar" dir="rtl">"#)
        .assert_see(r#"<meta name="robots" content="noindex, nofollow">"#);

    Ok(())
}

/// Guests' pages don't change: an invitation's hosts serve it, never the marketing site.
#[laravel::test(app = with_its_own_domain)]
async fn the_marketing_site_is_only_at_the_platforms_host(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.slug("layla-adam"))
        .create()
        .await?;
    let other = Invitation::factory().create().await?;

    for host in ["http://layla-adam.test", &at(&other, "")] {
        app.get(format!("{host}/"))
            .await
            .assert_inertia()
            .component("Invitation");
        for path in ["/en", "/en/", "/start", "/start?from=landing"] {
            app.get(format!("{host}{path}")).await.assert_not_found();
        }
    }
    app.get(at(&invitation, "/en")).await.assert_not_found();
    app.get("http://www.localhost:8000/en")
        .await
        .assert_status(301)
        .assert_redirect_to("http://localhost:8000/en");

    Ok(())
}

#[laravel::test]
async fn the_landing_page_knows_who_is_looking(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;
    let administrator = User::factory().admin().create().await?;

    app.get("/")
        .await
        .assert_inertia()
        .equals("visitor", "guest")
        .equals("registration_open", true);
    app.get("/")
        .acting_as(&customer)
        .await
        .assert_inertia()
        .equals("visitor", "customer");
    app.get("/en")
        .acting_as(&administrator)
        .await
        .assert_inertia()
        .equals("visitor", "administrator");

    Ok(())
}

#[laravel::test(app = with_sign_up_closed)]
async fn while_sign_up_is_closed_the_landing_page_asks_to_join(app: Application) {
    app.get("/")
        .await
        .assert_inertia()
        .component("Marketing/Landing")
        .equals("registration_open", false)
        .equals(
            "join.whatsapp",
            format!(
                "https://wa.me/{NUMBER}?text={}",
                "%D8%A7%D9%84%D8%B3%D9%84%D8%A7%D9%85%20%D8%B9%D9%84%D9%8A%D9%83%D9%85%D8%8C%20%D8%A3%D8%B1%D8%BA%D8%A8%20%D9%81%D9%8A%20%D8%A7%D9%84%D8%A7%D9%86%D8%B6%D9%85%D8%A7%D9%85%20%D8%A5%D9%84%D9%89%20%D9%85%D8%B1%D8%AD%D8%A8%20%D9%84%D8%A5%D9%86%D8%B4%D8%A7%D8%A1%20%D8%AF%D8%B9%D9%88%D8%A9."
            ),
        )
        .equals("join.email", "help@example.com");
    app.get("/en")
        .await
        .assert_inertia()
        .equals(
            "join.whatsapp",
            format!(
                "https://wa.me/{NUMBER}?text=Hello%2C%20I%20would%20like%20to%20join%20Marhab%20to%20make%20an%20invitation."
            ),
        )
        .equals(
            "join.email_link",
            "mailto:help@example.com?subject=Joining%20Marhab&body=Hello%2C%20I%20would%20like%20to%20join%20Marhab%20to%20make%20an%20invitation.",
        );
    app.get("/register").await.assert_not_found();
}

#[laravel::test(app = with_sign_up_closed_and_no_contact)]
async fn with_no_contact_the_join_section_has_no_link(app: Application) {
    app.get("/")
        .await
        .assert_inertia()
        .equals("join.whatsapp", serde_json::Value::Null)
        .equals("join.email_link", serde_json::Value::Null)
        .equals("join.email", serde_json::Value::Null);
}

#[laravel::test]
async fn start_sends_a_customer_to_create_an_invitation(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;
    let administrator = User::factory().admin().create().await?;

    app.get("/start?from=landing")
        .acting_as(&customer)
        .await
        .assert_redirect_to("/dashboard/invitations/create");
    app.get("/start?from=demo&theme=emerald")
        .acting_as(&customer)
        .await
        .assert_redirect_to("/dashboard/invitations/create?theme=emerald");
    app.get("/start?from=nowhere&theme=no-such-theme")
        .acting_as(&customer)
        .await
        .assert_redirect_to("/dashboard/invitations/create");
    app.get("/start?from=landing")
        .acting_as(&administrator)
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn with_sign_up_open_start_signs_a_visitor_in_before_creating(app: Application) {
    app.get("/start?from=landing&lang=en")
        .await
        .assert_redirect_to("/dashboard/invitations/create");
    app.get("/dashboard/invitations/create")
        .await
        .assert_redirect_to("/login");
    app.get("/login")
        .await
        .assert_inertia()
        .component("Login")
        .equals("registration_open", true);
}

#[laravel::test(app = with_sign_up_closed)]
async fn with_sign_up_closed_start_leads_to_the_join_section(app: Application) -> laravel::Result<()> {
    app.get("/start?from=landing").await.assert_redirect_to("/#join");
    app.get("/start?from=landing&lang=en")
        .await
        .assert_redirect_to("/en#join");
    app.get("/start?lang=fr").await.assert_redirect_to("/#join");

    let customer = User::factory().create().await?;
    app.get("/start?from=landing")
        .acting_as(&customer)
        .await
        .assert_redirect_to("/dashboard/invitations/create");

    Ok(())
}

#[laravel::test(app = sending_the_platform_home_to_an_invitation)]
async fn with_the_home_sent_to_an_invitation_english_is_the_landing_pages_one_address(app: Application) {
    app.get("/")
        .await
        .assert_redirect_to("http://layla-adam.localhost:8000");

    let response = app.get("/en").await;
    let html = response.text();
    assert!(
        html.contains(r#"rel="alternate" href="http://localhost:8000/en" hreflang="en""#),
        "{html}"
    );
    assert!(
        html.contains(r#"rel="alternate" href="http://localhost:8000/en" hreflang="x-default""#),
        "{html}"
    );
    assert!(!html.contains(r#"hreflang="ar""#), "{html}");
    response
        .assert_inertia()
        .component("Marketing/Landing")
        .equals("other_language", serde_json::Value::Null);

    app.get("/start?from=landing").await.assert_redirect_to("/en#join");
}

#[laravel::test]
async fn an_account_deleted_lands_on_the_landing_page_saying_so(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let deleted = app
        .delete("/account")
        .acting_as(&user)
        .from("/account")
        .form([("password", "password"), ("email", user.email.as_str())])
        .await;
    deleted.assert_redirect_to("/");

    app.get("/")
        .with_cookies_from(&deleted)
        .await
        .assert_inertia()
        .component("Marketing/Landing")
        .equals("status", "account-deleted");

    Ok(())
}

#[test]
fn every_marketing_address_comes_from_its_arabic_one() {
    use app::http::Lang;

    assert_eq!(Lang::Ar.path("/"), "/");
    assert_eq!(Lang::En.path("/"), "/en");
    assert_eq!(Lang::Ar.path("/pricing"), "/pricing");
    assert_eq!(Lang::En.path("/pricing"), "/en/pricing");
    assert_eq!(Lang::Ar.path("/#join"), "/#join");
    assert_eq!(Lang::En.path("/#join"), "/en#join");
    assert_eq!(Lang::of_path("/en"), Lang::En);
    assert_eq!(Lang::of_path("/en/pricing"), Lang::En);
    assert_eq!(Lang::of_path("/english"), Lang::Ar);
    assert_eq!(Lang::of_path("/"), Lang::Ar);
}

#[laravel::test]
async fn english_has_one_address_for_its_landing_page(app: Application) {
    app.get("/en/").await.assert_status(301).assert_redirect_to("/en");
}

/// Someone signed in already has an account, so they are neither told about the closed beta nor asked to join.
#[laravel::test(app = with_sign_up_closed)]
async fn only_a_visitor_without_an_account_is_asked_to_join(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;
    let administrator = User::factory().admin().create().await?;
    let question = format!("https://wa.me/{NUMBER}?text=Hello%2C%20I%20have%20a%20question%20about%20Marhab.");

    app.get("/en").await.assert_inertia().equals("asks_to_join", true);
    for user in [&customer, &administrator] {
        app.get("/en")
            .acting_as(user)
            .await
            .assert_inertia()
            .equals("registration_open", false)
            .equals("asks_to_join", false)
            .equals("join.whatsapp", question.as_str())
            .equals(
                "join.email_link",
                "mailto:help@example.com?subject=A%20question%20about%20Marhab&body=Hello%2C%20I%20have%20a%20question%20about%20Marhab.",
            );
    }

    Ok(())
}

#[laravel::test]
async fn with_sign_up_open_nobody_is_asked_to_join(app: Application) {
    app.get("/").await.assert_inertia().equals("asks_to_join", false);
}

#[laravel::test(app = sending_the_platform_home_to_an_invitation)]
async fn signing_out_and_deleting_an_account_land_on_english_while_home_is_an_invitation(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.delete("/session")
        .acting_as(&user)
        .await
        .assert_redirect_to("/en")
        .assert_guest();

    let other = User::factory().create().await?;
    app.delete("/account")
        .acting_as(&other)
        .from("/account")
        .form([("password", "password"), ("email", other.email.as_str())])
        .await
        .assert_redirect_to("/en")
        .assert_session_has("status", "account-deleted");

    Ok(())
}

/// The root view's indexing: an invitation's page is for search engines and link previews, the page of one that has
/// ended is not, like every platform page but the marketing site's.
#[laravel::test]
async fn an_invitation_is_indexable_and_an_ended_one_is_not(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .component("Invitation");
    app.get(at(&invitation, "/"))
        .await
        .assert_see(r#"<html lang="ar" dir="rtl">"#)
        .assert_see(r#"property="og:image""#)
        .assert_dont_see(r#"name="robots""#);

    let mut ended = Invitation::factory().create().await?;
    update!(ended {
        expires_at: Some(laravel::now().timestamp()),
    })
    .await?;
    app.travel(1.hour());
    app.get(at(&ended, "/")).await.assert_inertia().component("Closed");
    app.get(at(&ended, "/"))
        .await
        .assert_see(r#"<html lang="ar" dir="rtl">"#)
        .assert_see(r#"<meta name="robots" content="noindex, nofollow">"#);

    Ok(())
}
