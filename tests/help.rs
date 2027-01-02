use app::models::User;
use laravel::testing::prelude::*;
use serde_json::Value;

/// A made-up number: 999 is no country's code.
const NUMBER: &str = "999123456789";

fn with_both_contacts() -> Application {
    app::testing::configure()
        .with_envs([("SUPPORT_WHATSAPP", NUMBER), ("SUPPORT_EMAIL", "help@example.com")])
        .create()
}

fn with_sign_up_closed() -> Application {
    app::testing::configure()
        .with_envs([
            ("REGISTRATION_OPEN", "false"),
            ("SUPPORT_WHATSAPP", NUMBER),
            ("SUPPORT_EMAIL", "help@example.com"),
        ])
        .create()
}

#[laravel::test(app = with_both_contacts)]
async fn help_is_in_arabic_at_its_address_and_in_english_under_en(app: Application) {
    for (path, lang, dir, title, whatsapp, email_link) in [
        (
            "/help",
            "ar",
            "rtl",
            "المساعدة والأسئلة الشائعة · مرحب",
            format!(
                "https://wa.me/{NUMBER}?text={}",
                "%D8%A7%D9%84%D8%B3%D9%84%D8%A7%D9%85%20%D8%B9%D9%84%D9%8A%D9%83%D9%85%D8%8C%20%D9%84%D8%AF%D9%8A%D9%91%20%D8%B3%D8%A4%D8%A7%D9%84%20%D8%B9%D9%86%20%D9%85%D8%B1%D8%AD%D8%A8."
            ),
            "mailto:help@example.com?subject=%D8%B3%D8%A4%D8%A7%D9%84%20%D8%B9%D9%86%20%D9%85%D8%B1%D8%AD%D8%A8&body=%D8%A7%D9%84%D8%B3%D9%84%D8%A7%D9%85%20%D8%B9%D9%84%D9%8A%D9%83%D9%85%D8%8C%20%D9%84%D8%AF%D9%8A%D9%91%20%D8%B3%D8%A4%D8%A7%D9%84%20%D8%B9%D9%86%20%D9%85%D8%B1%D8%AD%D8%A8.",
        ),
        (
            "/en/help",
            "en",
            "ltr",
            "Help and questions · Marhab",
            format!("https://wa.me/{NUMBER}?text=Hello%2C%20I%20have%20a%20question%20about%20Marhab."),
            "mailto:help@example.com?subject=A%20question%20about%20Marhab&body=Hello%2C%20I%20have%20a%20question%20about%20Marhab.",
        ),
    ] {
        let response = app.get(path).await;
        response
            .assert_ok()
            .assert_see(&format!(r#"<html lang="{lang}" dir="{dir}">"#))
            .assert_dont_see(r#"name="robots""#);
        let html = response.text();
        for alternate in [
            r#"rel="alternate" href="http://localhost:8000/help" hreflang="ar""#,
            r#"rel="alternate" href="http://localhost:8000/en/help" hreflang="en""#,
            r#"rel="alternate" href="http://localhost:8000/help" hreflang="x-default""#,
        ] {
            assert!(html.contains(alternate), "{path} names {alternate}");
        }
        let en = |page: &str| {
            if lang == "ar" {
                page.to_string()
            } else {
                format!("/en{page}")
            }
        };
        response
            .assert_inertia()
            .component("Marketing/Help")
            .equals("lang", lang)
            .equals("visitor", "guest")
            .equals("asks_to_join", false)
            .equals("other_language", if lang == "ar" { "/en/help" } else { "/help" })
            .equals(
                "start",
                if lang == "ar" {
                    "/start?from=help"
                } else {
                    "/start?from=help&lang=en"
                },
            )
            .equals("contact.whatsapp", whatsapp.as_str())
            .equals("contact.email_link", email_link)
            .equals("contact.email", "help@example.com")
            .has_count("questions", 14)
            .equals("questions.0.id", "what")
            .equals("questions.0.link.href", en("/templates"))
            .equals(
                "questions.2.answer.1",
                if lang == "ar" {
                    "حين تصبح الدعوة جاهزة تطلبون باقتها برسالة واتساب أو بريد من تبويب «الباقة» في صفحة الدعوة، بزرّ «اطلب هذه الباقة»، فنردّ عليكم بطريقة الدفع، وحين يصلنا المبلغ نفعّل الباقة، فتظهر في التبويب وتستطيعون نشر الدعوة."
                } else {
                    "When the invitation is ready, you ask for its package by a WhatsApp message or an email from the Package tab of the invitation’s dashboard. We reply with how to pay, and once the payment reaches us we activate the package, which then shows in the tab, and you can publish the invitation."
                },
            )
            // With sign-up open, there is no closed beta to mention.
            .has_count("questions.1.answer", 1)
            .equals("questions.4.id", "occasions")
            .equals("questions.5.id", "account")
            .has_count("questions.6.items", 3)
            .equals("questions.6.link.href", en("/pricing"))
            // Retention needs STORAGE_EXPIRE and a delivering mailer, which tests have neither of.
            .equals(
                "questions.10.answer.1",
                if lang == "ar" {
                    "وتبقى المرفقات ما بقيت الدعوة، حتى تحذفوا التهنئة أو الدعوة أو حسابكم."
                } else {
                    "Attachments stay as long as the invitation does, until you delete the wish, the invitation or your account."
                },
            )
            .equals("questions.9.link.href", en("/privacy"))
            .equals("questions.12.link.href", en("/refunds"));
        app.get(path)
            .await
            .assert_head()
            .title(title)
            .has("description")
            .link("canonical", &format!("http://localhost:8000{path}"));
    }
}

#[laravel::test]
async fn the_help_page_with_neither_contact_set_says_they_are_coming(app: Application) {
    app.get("/help")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("contact.whatsapp", Value::Null)
        .equals("contact.email_link", Value::Null)
        .equals("contact.email", Value::Null)
        .equals(
            "questions.2.answer.1",
            "حين تصبح الدعوة جاهزة تطلبون باقتها من تبويب «الباقة» في صفحة الدعوة، وسنضيف هناك قريباً طريقة التواصل معنا لطلبها. ثم نردّ عليكم بطريقة الدفع، وحين يصلنا المبلغ نفعّل الباقة.",
        );
}

#[laravel::test(app = with_sign_up_closed)]
async fn while_sign_up_is_closed_help_asks_a_visitor_to_join(app: Application) -> laravel::Result<()> {
    app.get("/en/help")
        .await
        .assert_inertia()
        .equals("asks_to_join", true)
        .equals(
            "questions.1.answer.1",
            "Marhab is in a closed beta for now, and accounts are opened by invitation.",
        )
        .equals("questions.5.link.href", "#contact")
        .equals(
            "contact.whatsapp",
            format!(
                "https://wa.me/{NUMBER}?text=Hello%2C%20I%20would%20like%20to%20join%20Marhab%20to%20make%20an%20invitation."
            ),
        );

    // Anyone signed in has an account, so they are asked for their question instead.
    let customer = User::factory().create().await?;
    app.get("/en/help")
        .acting_as(&customer)
        .await
        .assert_inertia()
        .equals("visitor", "customer")
        .equals("asks_to_join", false)
        .equals(
            "contact.whatsapp",
            format!("https://wa.me/{NUMBER}?text=Hello%2C%20I%20have%20a%20question%20about%20Marhab."),
        );

    Ok(())
}

/// The landing page's first questions are the help page's, and it leads there.
#[laravel::test(app = with_both_contacts)]
async fn the_landing_page_answers_its_first_questions_and_leads_to_help(app: Application) {
    for (path, help) in [("/", "/help"), ("/en", "/en/help")] {
        app.get(path)
            .await
            .assert_inertia()
            .component("Marketing/Landing")
            .equals("help", help)
            .has_count("questions", 4)
            .equals("questions.0.id", "what")
            .equals("questions.3.id", "languages");
    }
}

/// The pricing page's refund line leads to the refund policy, which states the whole rule.
#[laravel::test]
async fn pricing_leads_to_the_refund_policy(app: Application) {
    app.get("/pricing").await.assert_inertia().equals("refunds", "/refunds");
    app.get("/en/pricing")
        .await
        .assert_inertia()
        .equals("refunds", "/en/refunds");
}

/// The FAQ is written from what the app does: no online payment, activation by hand, the closed beta, attachments
/// and their removal only while it runs, and no promise of a turnaround.
#[test]
fn the_faq_says_what_the_platform_does() {
    let faq = std::fs::read_to_string("src/http/handlers/marketing/faq.rs").unwrap();
    for said in [
        "لا دفع إلكترونياً بعد، وتُفعَّل كل باقة يدوياً.",
        "There is no online payment yet, and each package is activated by hand.",
        "ومرحب الآن في مرحلة تجريبية، نفتح فيها الحسابات بدعوة.",
        "Marhab is in a closed beta for now, and accounts are opened by invitation.",
        "لا نعد بمدة محددة للرد أو التفعيل.",
        "We do not promise how soon we reply or activate it.",
        "facts.retention",
        "The dashboard and sign-up are in Arabic for now.",
        "حتى ثلاثين يوماً بعد يومها",
    ] {
        assert!(faq.contains(said), "the FAQ says {said}");
    }
    let invitation = std::fs::read_to_string("src/models/invitation.rs").unwrap();
    assert!(invitation.contains("pub const WISHES_STAY_OPEN_FOR_DAYS: i64 = 30;"));
}

/// The contact section names only the channels that are set, as the FAQ's request answer does.
#[test]
fn the_contact_section_names_only_the_channels_set() {
    let help = std::fs::read_to_string("resources/js/pages/Marketing/Help.vue").unwrap();
    for said in [
        "channel: { both: 'على واتساب أو بالبريد', whatsapp: 'على واتساب', email: 'بالبريد' }",
        "channel: { both: 'on WhatsApp or by email', whatsapp: 'on WhatsApp', email: 'by email' }",
        "t.joinText(by) : t.contactText(by)",
        "t.noForm(by)",
    ] {
        assert!(help.contains(said), "Help.vue says {said}");
    }
}

/// The FAQ quotes the refund rule and the removal of attachments as the Package tab and the pricing page say them.
#[test]
fn the_faq_says_the_package_rules_as_the_package_tab_does() {
    let rules = std::fs::read_to_string("resources/js/packages.ts").unwrap();
    for said in app::http::handlers::marketing::faq::REFUND
        .into_iter()
        .chain(app::http::handlers::marketing::faq::RETENTION)
    {
        assert!(rules.contains(&format!("'{said}'")), "packageRules says {said}");
    }
}
