use app::config::services::Support;
use app::models::{Entitlement, EntitlementSource, Invitation, Package, User};
use app::support::package_requests::{self, Contact};
use app::testing::dashboard;
use laravel::config::app::Environment;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// A made-up number: 999 is no country's code.
const NUMBER: &str = "+999 1234-5678";

fn with_whatsapp() -> Application {
    app::testing::configure().with_env("SUPPORT_WHATSAPP", NUMBER).create()
}

fn with_both() -> Application {
    app::testing::configure()
        .with_envs([("SUPPORT_WHATSAPP", NUMBER), ("SUPPORT_EMAIL", "help@example.com")])
        .create()
}

fn with_email() -> Application {
    app::testing::configure()
        .with_env("SUPPORT_EMAIL", "help@example.com")
        .create()
}

fn with_an_unusable_number() -> Application {
    app::testing::configure()
        .with_env("SUPPORT_WHATSAPP", "call us")
        .create()
}

fn with_a_local_number() -> Application {
    app::testing::configure()
        .with_env("SUPPORT_WHATSAPP", "0999123456")
        .create()
}

fn with_an_international_prefix() -> Application {
    app::testing::configure()
        .with_env("SUPPORT_WHATSAPP", "00999 1234 5678")
        .create()
}

fn with_whatsapp_and_its_own_domain() -> Application {
    app::testing::configure()
        .with_envs([
            ("SUPPORT_WHATSAPP", NUMBER),
            ("INVITATION_DOMAINS", "owies-israa.test=owies-israa"),
        ])
        .create()
}

async fn owned() -> laravel::Result<(User, Invitation)> {
    let owner = User::factory().create().await?;
    let invitation = Invitation::factory().for_(Invitation::user, &owner).create().await?;

    Ok((owner, invitation))
}

async fn package_tab(app: &Application, owner: &User, invitation: &Invitation) -> Value {
    app.get(dashboard(invitation, "/package"))
        .acting_as(owner)
        .await
        .assert_inertia()
        .prop("packages")
        .cloned()
        .expect("the packages are listed")
}

/// The text a link carries, decoded as WhatsApp and mail clients read it.
fn carried(link: &Value, key: &str) -> String {
    let link = link.as_str().expect("a link");
    assert!(!link.contains('+') && !link.contains(' '), "spaces are %20: {link}");

    url::Url::parse(link)
        .expect("a well-formed link")
        .query_pairs()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value.into_owned())
        .expect("the link carries the message")
}

#[laravel::test(app = with_whatsapp)]
async fn each_package_asks_by_whatsapp_naming_itself_and_the_invitation(app: Application) -> laravel::Result<()> {
    let (owner, invitation) = owned().await?;
    let address = format!("http://{}.localhost:8000", invitation.slug);

    let packages = package_tab(&app, &owner, &invitation).await;

    let standard = &packages[1];
    let link = standard["request"]["whatsapp"].as_str().expect("a WhatsApp link");
    assert!(link.starts_with("https://wa.me/99912345678?text="), "{link}");
    assert_eq!(
        carried(&standard["request"]["whatsapp"], "text"),
        format!("السلام عليكم، أرغب في باقة «مميّزة» لدعوتي:\n{address}\nالسعر: 15 دولاراً")
    );
    assert_eq!(standard["request"]["due_shown"], standard["price_shown"]);
    assert_eq!(standard["request"]["upgrade"], json!(false));
    assert_eq!(standard["request"]["email"], json!(null));
    for offer in packages.as_array().expect("a list") {
        assert!(
            offer["request"]["whatsapp"].is_string(),
            "every package can be asked for"
        );
    }

    app.get(dashboard(&invitation, "/package"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("can_request", true)
        .equals("support_email", json!(null));

    Ok(())
}

#[laravel::test(app = with_whatsapp_and_its_own_domain)]
async fn the_message_names_a_domain_of_its_own(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let invitation = Invitation::factory()
        .for_(Invitation::user, &owner)
        .state(|invitation, _| invitation.slug("owies-israa"))
        .create()
        .await?;

    let packages = package_tab(&app, &owner, &invitation).await;

    let text = carried(&packages[0]["request"]["whatsapp"], "text");
    assert!(text.contains("\nhttp://owies-israa.test\n"), "{text}");
    assert!(!text.contains("localhost"), "{text}");

    Ok(())
}

#[laravel::test(app = with_whatsapp)]
async fn the_price_is_as_the_account_reads_it(app: Application) -> laravel::Result<()> {
    let (mut owner, invitation) = owned().await?;
    update!(owner {
        currency: Some("QAR".to_string())
    })
    .await?;

    let packages = package_tab(&app, &owner, &invitation).await;

    assert!(
        carried(&packages[0]["request"]["whatsapp"], "text").ends_with("\nالسعر: 5 دولارات (تقريباً 18 ر.ق)"),
        "the same price the panel shows"
    );

    Ok(())
}

#[laravel::test(app = with_whatsapp)]
async fn an_upgrade_is_asked_for_the_difference(app: Application) -> laravel::Result<()> {
    let (owner, invitation) = owned().await?;
    app.command(&format!("package:grant {} basic --paid=5 --note=x", invitation.slug))
        .await
        .assert_successful();

    let packages = package_tab(&app, &owner, &invitation).await;

    assert_eq!(packages[0]["request"], json!(null), "not the one it has");
    assert_eq!(packages[1]["request"]["upgrade"], json!(true));
    assert_eq!(packages[1]["request"]["due_shown"], "10 دولارات");
    assert!(
        carried(&packages[2]["request"]["whatsapp"], "text")
            .starts_with("السلام عليكم، أرغب في الترقية إلى باقة «فاخرة» لدعوتي:")
    );
    assert!(carried(&packages[2]["request"]["whatsapp"], "text").ends_with("\nفرق السعر: 20 دولاراً"));

    app.command(&format!("package:grant {} premium --paid=20 --note=x", invitation.slug))
        .await
        .assert_successful();
    let packages = package_tab(&app, &owner, &invitation).await;
    assert!(
        packages
            .as_array()
            .expect("a list")
            .iter()
            .all(|offer| offer["request"].is_null()),
        "nothing pricier to ask for"
    );

    Ok(())
}

#[laravel::test(app = with_whatsapp)]
async fn an_ended_package_is_asked_for_again_at_full_price(app: Application) -> laravel::Result<()> {
    let (owner, mut invitation) = owned().await?;
    app.command(&format!("package:grant {} premium --paid=25 --note=x", invitation.slug))
        .await
        .assert_successful();
    invitation = Invitation::find_or_fail(invitation.id).await?;
    invitation.set_expiry(Some(laravel::now().timestamp())).await?;

    let packages = package_tab(&app, &owner, &invitation).await;

    assert_eq!(packages[0]["request"]["upgrade"], json!(false));
    assert_eq!(packages[2]["request"]["due_shown"], "25 دولاراً");
    assert!(carried(&packages[2]["request"]["whatsapp"], "text").contains("أرغب في باقة «فاخرة»"));

    Ok(())
}

#[laravel::test(app = with_whatsapp)]
async fn a_complimentary_package_asks_for_nothing(app: Application) -> laravel::Result<()> {
    let (owner, invitation) = owned().await?;
    create!(Entitlement {
        invitation_id: invitation.id,
        package_id: None::<u64>,
        snapshot: r#"{"slug":"complimentary","name_ar":"مجانية","name_en":"Complimentary","price":0,"limits":{}}"#,
        paid: 0_u64,
        paid_currency: app::support::money::Unit::Usd,
        source: EntitlementSource::Complimentary,
        note: "A gift",
        started_at: laravel::now().timestamp(),
    })
    .await?;

    let packages = package_tab(&app, &owner, &invitation).await;

    assert!(
        packages
            .as_array()
            .expect("a list")
            .iter()
            .all(|offer| offer["request"].is_null())
    );

    Ok(())
}

#[laravel::test(app = with_both)]
async fn email_is_offered_beside_whatsapp(app: Application) -> laravel::Result<()> {
    let (owner, invitation) = owned().await?;

    let packages = package_tab(&app, &owner, &invitation).await;

    let email = packages[2]["request"]["email"].as_str().expect("an email link");
    assert!(email.starts_with("mailto:help@example.com?subject="), "{email}");
    assert_eq!(carried(&packages[2]["request"]["email"], "subject"), "طلب باقة «فاخرة»");
    assert_eq!(
        carried(&packages[2]["request"]["email"], "body"),
        carried(&packages[2]["request"]["whatsapp"], "text").replace('\n', "\r\n"),
        "the same text, its lines broken as email breaks them"
    );
    app.get(dashboard(&invitation, "/package"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("support_email", "help@example.com");

    Ok(())
}

#[laravel::test(app = with_email)]
async fn email_alone_is_enough(app: Application) -> laravel::Result<()> {
    let (owner, invitation) = owned().await?;

    let packages = package_tab(&app, &owner, &invitation).await;

    assert_eq!(packages[0]["request"]["whatsapp"], json!(null));
    assert!(packages[0]["request"]["email"].is_string());

    Ok(())
}

#[laravel::test]
async fn without_a_contact_there_is_no_link(app: Application) -> laravel::Result<()> {
    let (owner, invitation) = owned().await?;

    app.get(dashboard(&invitation, "/package"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("can_request", false)
        .equals("packages.0.request.whatsapp", json!(null))
        .equals("packages.0.request.email", json!(null))
        .equals("packages.0.request.due_shown", "5 دولارات");

    Ok(())
}

#[laravel::test(app = with_an_unusable_number)]
async fn a_number_that_isnt_one_gives_no_link(app: Application) -> laravel::Result<()> {
    let (owner, invitation) = owned().await?;

    app.get(dashboard(&invitation, "/package"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("can_request", false)
        .equals("packages.0.request.whatsapp", json!(null));

    Ok(())
}

#[laravel::test(app = with_a_local_number)]
async fn a_local_number_gives_no_link(app: Application) -> laravel::Result<()> {
    let (owner, invitation) = owned().await?;

    app.get(dashboard(&invitation, "/package"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("can_request", false)
        .equals("packages.0.request.whatsapp", json!(null));

    Ok(())
}

#[laravel::test(app = with_an_international_prefix)]
async fn an_international_prefix_is_dropped(app: Application) -> laravel::Result<()> {
    let (owner, invitation) = owned().await?;

    let packages = package_tab(&app, &owner, &invitation).await;

    let link = packages[0]["request"]["whatsapp"].as_str().expect("a WhatsApp link");
    assert!(link.starts_with("https://wa.me/99912345678?text="), "{link}");

    Ok(())
}

#[laravel::test(app = with_both)]
async fn email_breaks_lines_as_crlf_and_whatsapp_as_lf(app: Application) -> laravel::Result<()> {
    let (owner, invitation) = owned().await?;

    let packages = package_tab(&app, &owner, &invitation).await;

    let whatsapp = packages[0]["request"]["whatsapp"].as_str().expect("a WhatsApp link");
    let email = packages[0]["request"]["email"].as_str().expect("an email link");
    assert!(whatsapp.contains("%0A") && !whatsapp.contains("%0D"), "{whatsapp}");
    assert!(email.contains("%0D%0A"), "{email}");
    assert_eq!(
        email.matches("%0A").count(),
        email.matches("%0D%0A").count(),
        "every break is CRLF"
    );

    Ok(())
}

#[laravel::test(app = with_both)]
async fn characters_a_link_reads_stay_in_the_text(app: Application) -> laravel::Result<()> {
    let (owner, invitation) = owned().await?;
    let mut basic = Package::find_by_slug("basic").await?.expect("basic is sold");
    update!(basic {
        name_ar: "ذهبية & #1 +".to_string()
    })
    .await?;

    let packages = package_tab(&app, &owner, &invitation).await;

    let whatsapp = packages[0]["request"]["whatsapp"].as_str().expect("a WhatsApp link");
    assert!(whatsapp.contains("%20%26%20%231%20%2B"), "{whatsapp}");
    assert!(carried(&packages[0]["request"]["whatsapp"], "text").contains("«ذهبية & #1 +»"));
    assert_eq!(
        carried(&packages[0]["request"]["email"], "subject"),
        "طلب باقة «ذهبية & #1 +»"
    );
    assert!(carried(&packages[0]["request"]["email"], "body").contains("«ذهبية & #1 +»"));

    Ok(())
}

#[laravel::test(app = with_whatsapp)]
async fn the_rsvp_limit_offers_an_upgrade_only_when_there_is_one(app: Application) -> laravel::Result<()> {
    let (owner, invitation) = owned().await?;
    let has_offers = async |path: &str| {
        app.get(dashboard(&invitation, path))
            .acting_as(&owner)
            .await
            .assert_inertia()
            .prop("has_offers")
            .cloned()
    };

    app.command(&format!("package:grant {} basic --paid=5 --note=x", invitation.slug))
        .await
        .assert_successful();
    assert_eq!(has_offers("/overview").await, Some(json!(true)));
    assert_eq!(has_offers("/rsvps").await, Some(json!(true)));

    app.command(&format!("package:grant {} premium --paid=20 --note=x", invitation.slug))
        .await
        .assert_successful();
    assert_eq!(has_offers("/overview").await, Some(json!(false)));
    assert_eq!(has_offers("/rsvps").await, Some(json!(false)));

    Ok(())
}

#[laravel::test(app = with_whatsapp)]
async fn another_customer_never_sees_the_request(app: Application) -> laravel::Result<()> {
    let (_, invitation) = owned().await?;
    let stranger = User::factory().create().await?;

    app.get(dashboard(&invitation, "/package"))
        .acting_as(&stranger)
        .await
        .assert_forbidden();

    Ok(())
}

fn support(whatsapp: Option<&str>, email: Option<&str>) -> Support {
    Support {
        whatsapp: whatsapp.map(str::to_string),
        email: email.map(str::to_string),
    }
}

#[test]
fn production_warns_at_startup_without_either_contact() {
    let neither = "Neither SUPPORT_WHATSAPP nor SUPPORT_EMAIL";
    let warns = |environment: &Environment, support: &Support, about: &str| {
        package_requests::startup_warnings(environment, support)
            .iter()
            .any(|warning| warning.starts_with(about))
    };

    assert!(warns(&Environment::Production, &support(None, None), neither));
    assert!(warns(&Environment::Production, &support(Some(""), Some(" ")), neither));
    assert!(warns(
        &Environment::Production,
        &support(Some("0"), Some("nobody")),
        neither
    ));
    assert!(package_requests::startup_warnings(&Environment::Production, &support(Some(NUMBER), None)).is_empty());
    assert!(
        package_requests::startup_warnings(&Environment::Production, &support(None, Some("help@example.com")))
            .is_empty()
    );
    assert!(package_requests::startup_warnings(&Environment::Local, &support(None, None)).is_empty());
}

#[test]
fn a_setting_given_but_unusable_is_named_in_any_environment() {
    for environment in [Environment::Local, Environment::Production] {
        let warnings =
            package_requests::startup_warnings(&environment, &support(Some("0999 123 456"), Some("help@example.com")));
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(warnings[0].starts_with("SUPPORT_WHATSAPP isn't a usable number"));

        let warnings =
            package_requests::startup_warnings(&environment, &support(Some(NUMBER), Some("help@example.com?cc=x")));
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(warnings[0].starts_with("SUPPORT_EMAIL isn't a usable address"));
    }
}

#[test]
fn a_number_is_read_in_international_form() {
    let usable = |number: &str| Contact::of(&support(Some(number), None)).is_set();

    assert!(usable("99912345678"));
    assert!(usable("+999 1234-5678"));
    assert!(usable("00999 1234 5678"), "a leading 00 is the international prefix");
    assert!(!usable("0999123456"), "a local number");
    assert!(!usable("000999123456"));
    assert!(!usable("+0999123456"));
    assert!(!usable("1234567"), "too short");
    assert!(!usable("9991234567890123"), "too long");
    assert!(!usable("999 12 34 56 ext 7"));
}

#[test]
fn an_address_that_would_break_the_link_is_refused() {
    let usable = |email: &str| Contact::of(&support(None, Some(email))).is_set();

    assert!(usable(" help@example.com "));
    for broken in [
        "help",
        "help @example.com",
        "help@example.com?cc=x",
        "a&b@example.com",
        "help@example.com#x",
        "100%@example.com",
    ] {
        assert!(!usable(broken), "{broken}");
    }
}
