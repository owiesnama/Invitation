use std::fs;
use std::path::PathBuf;

use app::models::Invitation;
use app::support::legal::{self, Policy};
use app::testing::at;
use laravel::testing::prelude::*;
use serde_json::Value;

/// A folder of the policies as they are in `resources/legal/`, changed by `edit`, for `legal:check` to read.
fn policies_in(folder: &str, edit: impl Fn(&str, &mut Value)) -> PathBuf {
    let folder = PathBuf::from("storage/app/testing/legal").join(folder);
    fs::create_dir_all(&folder).unwrap();
    for name in legal::POLICIES {
        let json = fs::read_to_string(format!("{}/{name}.json", legal::FOLDER)).unwrap();
        let mut policy: Value = serde_json::from_str(&json).unwrap();
        edit(name, &mut policy);
        fs::write(folder.join(format!("{name}.json")), policy.to_string()).unwrap();
    }

    folder
}

/// Every placeholder filled, as the owner would, and the text approved.
fn approve(_: &str, policy: &mut Value) {
    fill(policy);
    policy["approved"] = Value::Bool(true);
}

fn fill(value: &mut Value) {
    match value {
        Value::String(text) => {
            *text = text
                .replace("[للمالك: ", "«")
                .replace("[owner: ", "“")
                .replace(']', "”");
        }
        Value::Array(values) => values.iter_mut().for_each(fill),
        Value::Object(fields) => fields.values_mut().for_each(fill),
        _ => {}
    }
}

#[laravel::test]
async fn each_policy_is_in_arabic_at_its_address_and_in_english_under_en(app: Application) -> laravel::Result<()> {
    for name in legal::POLICIES {
        let policy = Policy::find(name)?;
        for (path, lang, dir, text) in [
            (format!("/{name}"), "ar", "rtl", &policy.ar),
            (format!("/en/{name}"), "en", "ltr", &policy.en),
        ] {
            let response = app.get(&path).await;
            response
                .assert_ok()
                .assert_see(&format!(r#"<html lang="{lang}" dir="{dir}">"#));
            let html = response.text();
            for alternate in [
                format!(r#"rel="alternate" href="http://localhost:8000/{name}" hreflang="ar""#),
                format!(r#"rel="alternate" href="http://localhost:8000/en/{name}" hreflang="en""#),
                format!(r#"rel="alternate" href="http://localhost:8000/{name}" hreflang="x-default""#),
            ] {
                assert!(html.contains(&alternate), "{path} names {alternate}");
            }
            response
                .assert_inertia()
                .component("Marketing/Legal")
                .equals("lang", lang)
                .equals("policy", name)
                .equals("text.title", text.title.as_str())
                .equals("updated", policy.updated.as_str())
                .equals(
                    "other_language",
                    if lang == "ar" {
                        format!("/en/{name}")
                    } else {
                        format!("/{name}")
                    },
                )
                .equals(
                    "help",
                    if lang == "ar" {
                        "/help#contact"
                    } else {
                        "/en/help#contact"
                    },
                )
                .has_count("text.sections", text.sections.len());
            let suffix = if lang == "ar" { "مرحب" } else { "Marhab" };
            app.get(&path)
                .await
                .assert_head()
                .title(&format!("{} · {suffix}", text.title))
                .has("description")
                .link("canonical", &format!("http://localhost:8000{path}"));
        }
    }

    Ok(())
}

/// Until the owner has filled every placeholder and approved the text, each page says it is a draft and stays out of
/// search, in both languages.
#[laravel::test]
async fn a_policy_with_a_placeholder_is_a_draft_kept_out_of_search(app: Application) -> laravel::Result<()> {
    for name in legal::POLICIES {
        assert!(Policy::find(name)?.is_draft(), "{name} is still the owner's to approve");
        for path in [format!("/{name}"), format!("/en/{name}")] {
            app.get(&path)
                .await
                .assert_ok()
                .assert_see(r#"<meta name="robots" content="noindex, nofollow">"#)
                .assert_inertia()
                .equals("draft", true);
        }
    }
    // The other marketing pages stay indexable.
    app.get("/help").await.assert_dont_see(r#"name="robots""#);

    Ok(())
}

#[laravel::test]
async fn legal_check_fails_while_a_placeholder_or_the_draft_flag_remains(app: Application) {
    app.command("legal:check")
        .await
        .assert_failed()
        .assert_error_output_contains("terms: a draft, not approved")
        .assert_error_output_contains("3 of 3 policies are drafts")
        .assert_output_contains("terms (ar), من يدير مرحب: [للمالك: الاسم القانوني للجهة أو الشخص الذي يدير مرحب]")
        .assert_output_contains("privacy (en), Who we are: [owner: registered address]");

    // Approved, but with one placeholder left in English.
    let one_left = policies_in("one-left", |name, policy| {
        approve(name, policy);
        if name == "refunds" {
            policy["en"]["sections"][0]["paragraphs"][0] = Value::String("Run by [owner: the entity].".into());
        }
    });
    app.command(&format!("legal:check --path={}", one_left.display()))
        .await
        .assert_failed()
        .assert_error_output_contains("refunds: a draft, 1 placeholders left.")
        .assert_output_contains("refunds (en), What this policy covers: [owner: the entity]")
        .assert_error_output_contains("1 of 3 policies are drafts");

    // Every placeholder filled, but the owner hasn't approved the privacy policy.
    let unapproved = policies_in("unapproved", |name, policy| {
        approve(name, policy);
        policy["approved"] = Value::Bool(name != "privacy");
    });
    app.command(&format!("legal:check --path={}", unapproved.display()))
        .await
        .assert_failed()
        .assert_error_output_contains("privacy: a draft, not approved, 0 placeholders left.");
}

#[laravel::test]
async fn legal_check_passes_once_every_policy_is_approved_with_nothing_left_to_fill(app: Application) {
    let approved = policies_in("approved", approve);

    app.command(&format!("legal:check --path={}", approved.display()))
        .await
        .assert_successful()
        .assert_error_output_contains("terms: approved, updated 2027-01-01.")
        .assert_error_output_contains("refunds: approved");
    for name in legal::POLICIES {
        let policy = Policy::read(&approved, name).unwrap();
        assert!(!policy.is_draft());
        assert!(policy.placeholders().is_empty());
    }
}

#[laravel::test]
async fn legal_check_refuses_a_policy_out_of_shape(app: Application) {
    let uneven = policies_in("uneven", |name, policy| {
        approve(name, policy);
        if name == "terms" {
            policy["en"]["sections"].as_array_mut().unwrap().pop();
            policy["updated"] = Value::String("soon".into());
        }
    });

    app.command(&format!("legal:check --path={}", uneven.display()))
        .await
        .assert_failed()
        .assert_error_output_contains("terms.json: `updated` is `soon`")
        .assert_error_output_contains("Arabic has 15 sections and English 14");
}

/// The files the owner edits are always well formed, drafts or not, so CI on `saas` catches a broken one.
#[test]
fn the_policies_are_well_formed_in_both_languages() {
    for name in legal::POLICIES {
        let policy = Policy::find(name).unwrap();
        assert_eq!(policy.problems(), Vec::<String>::new(), "{name}");
        // Every placeholder has its counterpart in the other language.
        let placeholders = policy.placeholders();
        let count = |lang| {
            placeholders
                .iter()
                .filter(|placeholder| placeholder.lang == lang)
                .count()
        };
        assert_eq!(count(app::http::Lang::Ar), count(app::http::Lang::En), "{name}");
    }
}

/// The policies say what the app does: the README's refund rule, and every cookie and browser key the app sets.
#[test]
fn the_policies_state_what_the_app_does() {
    let refunds = fs::read_to_string("resources/legal/refunds.json").unwrap();
    for rule in [
        "تُسترد قيمة الباقة كاملة إن طلبت ذلك خلال 7 أيام من تفعيلها، ولم تُنشر الدعوة للضيوف قط.",
        "فيما عدا ذلك، يكون الاسترداد وفق تقديرنا.",
        "A package is refunded in full if you ask within 7 days of its activation and the invitation has never been published to guests.",
        "Otherwise, a refund is at our discretion.",
        "Nothing is deleted",
    ] {
        assert!(refunds.contains(rule), "the refund policy says {rule}");
    }

    let privacy = fs::read_to_string("resources/legal/privacy.json").unwrap();
    for name in [
        "XSRF-TOKEN",
        "known_device",
        "remember_web",
        "wedding-lang",
        "Google Fonts",
        "Cloudflare R2",
    ] {
        assert!(privacy.contains(name), "the privacy policy names {name}");
    }
    let sessions = fs::read_to_string("src/http/handlers/sessions.rs").unwrap();
    assert!(sessions.contains(r#"const KNOWN_DEVICE: &str = "known_device";"#));
    assert!(sessions.contains("const KNOWN_DEVICE_DAYS: i64 = 90;"));
    let invitation = fs::read_to_string("resources/js/invitation/useInvitation.ts").unwrap();
    assert!(invitation.contains("'wedding-lang'"));
}

#[laravel::test]
async fn an_unknown_policy_and_an_invitations_host_have_none(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;

    for path in ["/en/cookies", "/terms/more", "/en/terms/more"] {
        app.get(path).await.assert_not_found();
    }
    for path in ["/terms", "/privacy", "/refunds", "/en/privacy", "/help", "/en/help"] {
        app.get(at(&invitation, path)).await.assert_not_found();
    }

    Ok(())
}

/// Sign-up links to the terms and privacy policy it accepts, and every link the marketing footer holds answers.
#[laravel::test]
async fn sign_up_and_the_footer_link_to_pages_that_answer(app: Application) {
    let register = fs::read_to_string("resources/js/pages/Register.vue").unwrap();
    assert!(register.contains(r#"href="/terms""#) && register.contains(r#"href="/privacy""#));

    let layout = fs::read_to_string("resources/js/layouts/MarketingLayout.vue").unwrap();
    for path in ["/help", "/terms", "/privacy", "/refunds"] {
        for address in [path.to_string(), format!("/en{path}")] {
            assert!(layout.contains(&format!("'{address}'")), "the footer links {address}");
            app.get(&address).await.assert_ok();
        }
    }
}
