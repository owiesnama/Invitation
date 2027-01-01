use std::fs;
use std::path::PathBuf;

use app::http::Lang;
use app::models::Invitation;
use app::support::legal::{self, Policy};
use app::testing::at;
use laravel::testing::prelude::*;
use serde_json::Value;

/// A folder of the policies as they are in `resources/legal/`, changed by `edit`, for the pages and `legal:check` to
/// read instead, so no test depends on whether the owner has approved the real ones yet.
fn policies_in(folder: &str, edit: impl Fn(&str, &mut Value)) -> PathBuf {
    let folder = PathBuf::from("storage/app/testing/legal").join(folder);
    fs::create_dir_all(&folder).unwrap();
    for name in legal::POLICIES {
        let json = fs::read_to_string(format!("resources/legal/{name}.json")).unwrap();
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
            let mut filled = String::new();
            let mut rest = text.as_str();
            while let Some(start) = rest.find('[') {
                filled.push_str(&rest[..start]);
                rest = rest[start..].find(']').map_or("", |end| &rest[start + end + 1..]);
                filled.push_str("filled in");
            }
            filled.push_str(rest);
            *text = filled;
        }
        Value::Array(values) => values.iter_mut().for_each(fill),
        Value::Object(fields) => fields.values_mut().for_each(fill),
        _ => {}
    }
}

/// A draft whatever the real files' state: everything filled but one marker in each language, and not approved.
fn draft(name: &str, policy: &mut Value) {
    approve(name, policy);
    policy["approved"] = Value::Bool(false);
    policy["ar"]["sections"][0]["paragraphs"][0] = Value::String("يديره [للمالك: اسم الجهة].".into());
    policy["en"]["sections"][0]["paragraphs"][0] = Value::String("Run by [owner: the entity].".into());
}

fn with_draft_policies() -> Application {
    let folder = policies_in("draft", draft);
    app::testing::configure()
        .with_env("LEGAL_PATH", folder.to_str().unwrap())
        .create()
}

fn with_approved_policies() -> Application {
    let folder = policies_in("approved", approve);
    app::testing::configure()
        .with_env("LEGAL_PATH", folder.to_str().unwrap())
        .create()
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

/// Until the owner has filled every placeholder and approved the text, each page says it is a draft, highlights what is
/// left and stays out of search, in both languages.
#[laravel::test(app = with_draft_policies)]
async fn a_policy_with_a_placeholder_is_a_draft_kept_out_of_search(app: Application) -> laravel::Result<()> {
    for name in legal::POLICIES {
        assert!(Policy::find(name)?.is_draft());
        for (path, marker) in [
            (format!("/{name}"), "[للمالك: اسم الجهة]"),
            (format!("/en/{name}"), "[owner: the entity]"),
        ] {
            let response = app.get(&path).await;
            response
                .assert_ok()
                .assert_see(r#"<meta name="robots" content="noindex, nofollow">"#);
            let page = response.assert_inertia();
            page.equals("draft", true);
            assert!(
                page.prop("text.sections.0.paragraphs.0")
                    .unwrap()
                    .as_str()
                    .unwrap()
                    .contains(marker)
            );
        }
    }
    // The other marketing pages stay indexable.
    app.get("/help").await.assert_dont_see(r#"name="robots""#);

    Ok(())
}

/// Approved with nothing left to fill, a policy is an ordinary marketing page: indexable, with no draft note.
#[laravel::test(app = with_approved_policies)]
async fn an_approved_policy_is_indexable(app: Application) -> laravel::Result<()> {
    for name in legal::POLICIES {
        assert!(!Policy::find(name)?.is_draft());
        for path in [format!("/{name}"), format!("/en/{name}")] {
            app.get(&path)
                .await
                .assert_ok()
                .assert_dont_see(r#"name="robots""#)
                .assert_inertia()
                .equals("draft", false);
        }
    }

    Ok(())
}

#[laravel::test]
async fn legal_check_fails_while_a_placeholder_or_the_draft_flag_remains(app: Application) {
    let drafts = policies_in("check-draft", draft);
    app.command(&format!("legal:check --path={}", drafts.display()))
        .await
        .assert_failed()
        .assert_error_output_contains("terms: a draft, not approved, 2 placeholders left.")
        .assert_error_output_contains("3 of 3 policies are drafts")
        .assert_output_contains("terms (ar), من يدير مرحب: [للمالك: اسم الجهة]")
        .assert_output_contains("privacy (en), Who we are: [owner: the entity]");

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

/// A marker written in another case or with a space after its bracket is still one.
#[laravel::test]
async fn legal_check_finds_markers_whatever_their_case_and_spacing(app: Application) {
    for (folder, marker) in [
        ("upper", "[Owner: x]"),
        ("capitals", "[OWNER: x]"),
        ("spaced", "[ owner: x]"),
        ("spaced-ar", "[ للمالك: x]"),
    ] {
        let policies = policies_in(folder, |name, policy| {
            approve(name, policy);
            if name == "terms" {
                policy["en"]["sections"][1]["paragraphs"][0] = Value::String(format!("Text {marker}."));
            }
        });
        app.command(&format!("legal:check --path={}", policies.display()))
            .await
            .assert_failed()
            .assert_error_output_contains("terms: a draft, 1 placeholders left.")
            .assert_output_contains(marker);
    }
}

#[laravel::test]
async fn legal_check_passes_once_every_policy_is_approved_with_nothing_left_to_fill(app: Application) {
    let approved = policies_in("check-approved", approve);
    let updated = Policy::read(&approved, "terms").unwrap().updated;

    app.command(&format!("legal:check --path={}", approved.display()))
        .await
        .assert_successful()
        .assert_error_output_contains(&format!("terms: approved, updated {updated}."))
        .assert_error_output_contains("refunds: approved");
    for name in legal::POLICIES {
        let policy = Policy::read(&approved, name).unwrap();
        assert!(!policy.is_draft());
        assert!(policy.placeholders().is_empty());
    }
}

#[laravel::test]
async fn legal_check_refuses_a_policy_out_of_shape(app: Application) {
    let sections = Policy::read(&policies_in("count", approve), "terms")
        .unwrap()
        .ar
        .sections
        .len();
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
        .assert_error_output_contains(&format!("Arabic has {sections} sections and English {}", sections - 1));

    // Approved text with a bracket left in it, as a marker mistyped would leave, or an empty paragraph.
    for (folder, line, problem) in [
        (
            "bracket",
            "Run by [the entity].",
            "a bracket is left in the approved en text",
        ),
        (
            "mistyped",
            "Run by [ownr: the entity].",
            "a bracket is left in the approved en text",
        ),
        ("empty", " ", "has an empty paragraph or item"),
    ] {
        let policies = policies_in(folder, |name, policy| {
            approve(name, policy);
            if name == "refunds" {
                policy["en"]["sections"][0]["paragraphs"][0] = Value::String(line.into());
            }
        });
        app.command(&format!("legal:check --path={}", policies.display()))
            .await
            .assert_failed()
            .assert_error_output_contains(problem);
    }

    // A key the page doesn't read, such as a misspelt one, is refused rather than dropped.
    let unknown = policies_in("unknown", |name, policy| {
        approve(name, policy);
        if name == "privacy" {
            policy["en"]["sections"][0]["paragraph"] = Value::Array(vec![]);
        }
    });
    app.command(&format!("legal:check --path={}", unknown.display()))
        .await
        .assert_failed()
        .assert_error_output_contains("unknown field `paragraph`");
}

/// The files the owner edits are always well formed, drafts or not, so CI on `saas` catches a broken one. Only their
/// shape: whether they are still drafts is the owner's, and `legal:check`'s.
#[test]
fn the_policies_are_well_formed_in_both_languages() {
    for name in legal::POLICIES {
        let policy = Policy::read(std::path::Path::new("resources/legal"), name).unwrap();
        assert_eq!(policy.problems(), Vec::<String>::new(), "{name}");
        let placeholders = policy.placeholders();
        let count = |lang| {
            placeholders
                .iter()
                .filter(|placeholder| placeholder.lang == lang)
                .count()
        };
        assert_eq!(
            count(Lang::Ar),
            count(Lang::En),
            "{name}: every placeholder has its counterpart"
        );
    }
}

/// The figures the policies state are the code's: the refund's days (as `packageRules` says them), the sessions',
/// cookies' and backups' days, and every cookie and browser key the app sets.
#[test]
fn the_policies_state_what_the_app_does() {
    let rules = fs::read_to_string("resources/js/packages.ts").unwrap();
    let days = number_before(&rules, " days of its activation");
    assert_eq!(number_before(&rules, " يوماً من تفعيلها"), days);
    let refunds = fs::read_to_string("resources/legal/refunds.json").unwrap();
    assert_eq!(number_before(&refunds, " days of its activation"), days);
    assert_eq!(number_before(&refunds, " يوماً من تفعيلها"), days);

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
    // Sessions and XSRF-TOKEN: SESSION_LIFETIME in minutes.
    for env in ["deploy/production.env.example", ".env.example"] {
        assert!(
            fs::read_to_string(env).unwrap().contains("SESSION_LIFETIME=129600"),
            "{env}: 90 days"
        );
    }
    assert!(
        privacy.contains("ends after 90 days without use")
            && privacy.contains("XSRF-TOKEN, on the same pages, for 90 days")
    );
    let sessions = fs::read_to_string("src/http/handlers/sessions.rs").unwrap();
    assert!(sessions.contains(r#"const KNOWN_DEVICE: &str = "known_device";"#));
    assert!(sessions.contains("const KNOWN_DEVICE_DAYS: i64 = 90;") && privacy.contains("known_device, for 90 days"));
    assert!(privacy.contains("remember_web if you choose “remember me”, for 400 days"));
    assert!(
        fs::read_to_string("deploy/backup.sh")
            .unwrap()
            .contains(r#"keep_days="${KEEP_DAYS:-30}""#)
    );
    assert!(privacy.contains("kept on our server for 30 days"));
    assert_eq!(app::support::retention::REMOVAL_AFTER_DAYS, 90);
    assert_eq!(app::support::retention::NOTICE_DAYS, 14);
    assert!(
        privacy.contains("ninety days after the invitation’s period ends")
            && privacy.contains("at least fourteen days before")
    );
    let invitation = fs::read_to_string("resources/js/invitation/useInvitation.ts").unwrap();
    assert!(invitation.contains("'wedding-lang'"));
    let tried = fs::read_to_string("resources/js/tried.ts").unwrap();
    assert!(tried.contains("'marhab-tried'") && tried.contains("DAYS_KEPT = 30;"));
    assert!(privacy.contains("marhab-tried") && privacy.contains("for 30 days from the last change"));
}

/// The number written just before `after` in `text`.
fn number_before(text: &str, after: &str) -> u32 {
    let end = text.find(after).unwrap_or_else(|| panic!("`{after}` is written"));
    let digits: String = text[..end].chars().rev().take_while(char::is_ascii_digit).collect();

    digits.chars().rev().collect::<String>().parse().unwrap()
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
    assert!(register.contains(r#"href="/terms" target="_blank" rel="noopener""#));
    assert!(register.contains(r#"href="/privacy" target="_blank" rel="noopener""#));

    let layout = fs::read_to_string("resources/js/layouts/MarketingLayout.vue").unwrap();
    for path in ["/help", "/terms", "/privacy", "/refunds"] {
        for address in [path.to_string(), format!("/en{path}")] {
            assert!(layout.contains(&format!("'{address}'")), "the footer links {address}");
            app.get(&address).await.assert_ok();
        }
    }
}

/// The refund rule reads the same on the Package tab, the pricing page, the FAQ and the refund policy.
#[test]
fn the_refund_policy_says_the_refund_rule_as_the_pages_do() {
    let refunds = Policy::read(std::path::Path::new("resources/legal"), "refunds").unwrap();
    for (lang, rule) in [Lang::Ar, Lang::En]
        .into_iter()
        .zip(app::http::handlers::marketing::faq::REFUND)
    {
        // The rule's own sentence, before what a refund does.
        let sentence = &rule[..rule.find('.').unwrap() + 1];
        assert!(
            said(&refunds, lang).contains(sentence),
            "the refund policy says {sentence}"
        );
    }
}

/// Until checkout opens to customers (Phase 6's eighth pull request, which adds Paddle's part into the approved policies
/// for the owner to approve again), the policies say there is no online payment and name no payment provider or checkout.
#[test]
fn the_policies_offer_no_online_payment_before_checkout_opens() {
    for name in legal::POLICIES {
        let json = fs::read_to_string(format!("resources/legal/{name}.json"))
            .unwrap()
            .to_lowercase();
        for claim in [
            "paddle",
            "merchant of record",
            "checkout",
            "التاجر المسجّل",
            "عند الدفع",
            "صفحة الدفع",
        ] {
            assert!(
                !json.contains(claim),
                "the {name} policy says “{claim}” before checkout exists (if the owner's own wording uses it for something true today, update this test)"
            );
        }
    }
    for name in ["terms", "refunds"] {
        let policy = Policy::read(std::path::Path::new("resources/legal"), name).unwrap();
        assert!(
            said(&policy, Lang::Ar).contains("لا يتوفر الدفع عبر الإنترنت بعد"),
            "the {name} policy says so in Arabic (the owner's rewording may need this test updated)"
        );
        assert!(
            said(&policy, Lang::En).contains("Online payment is not offered yet"),
            "the {name} policy says so (the owner's rewording may need this test updated)"
        );
    }
}

/// Every paragraph and item of a policy in one language.
fn said(policy: &Policy, lang: Lang) -> String {
    policy
        .text(lang)
        .sections
        .iter()
        .flat_map(|section| section.paragraphs.iter().chain(&section.items))
        .cloned()
        .collect::<Vec<_>>()
        .join("\n")
}
