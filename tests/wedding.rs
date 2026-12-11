use app::models::User;
use laravel::testing::prelude::*;

fn new_details() -> serde_json::Value {
    json!({
        "groom": { "en": "Omar", "ar": "عمر" },
        "bride": { "en": "Huda", "ar": "هدى" },
        "groom_family": { "en": "The family of Omar", "ar": "آل عمر" },
        "bride_family": { "en": null, "ar": "آل هدى" },
        "title": { "en": "Our Wedding", "ar": "حفل زفافنا" },
        "invite": { "en": "Please join us for the wedding of", "ar": "يسعدنا دعوتكم لحضور زفاف" },
        "blessing": { "en": null, "ar": null },
        "closing": { "en": "See you there", "ar": "بانتظاركم" },
        "day": "2027-03-04",
        "time_zone": "Africa/Khartoum",
        "agenda": [
            {
                "title": { "en": "Marriage Contract", "ar": "عقد القران" },
                "start": "17:00",
                "end": null,
                "place": { "en": "Al-Nilein Mosque", "ar": "مسجد النيلين" },
                "address": { "en": null, "ar": null },
                "map": null,
            },
            {
                "title": { "en": "Dinner", "ar": "العشاء" },
                "start": "20:30",
                "end": "23:00",
                "place": { "en": "Corinthia Hotel", "ar": "فندق كورنثيا" },
                "address": { "en": "Nile Street, Khartoum", "ar": "شارع النيل، الخرطوم" },
                "map": "https://maps.example.com/corinthia",
            },
        ],
        "dress_code": { "en": "Formal", "ar": "رسمي" },
        "rsvp_by": { "en": null, "ar": null },
    })
}

#[laravel::test]
async fn the_couple_edit_what_their_invitation_says(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.get("/admin/theme")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("wedding.groom.en", "Owies")
        .equals("wedding.day", "2026-12-17")
        .has("wedding.agenda.0.title.ar");

    app.patch("/admin/wedding")
        .from("/admin/theme")
        .acting_as(&admin)
        .json(new_details())
        .await
        .assert_redirect_back_without_errors();

    app.get("/")
        .await
        .assert_inertia()
        .equals("wedding.groom.ar", "عمر")
        .equals("wedding.title.en", "Our Wedding")
        .equals("wedding.bride_family.en", json!(null))
        .equals("wedding.day", "2027-03-04")
        .equals("wedding.time_zone", "Africa/Khartoum")
        .has_count("wedding.agenda", 2)
        .equals("wedding.agenda.0.title.ar", "عقد القران")
        .equals("wedding.agenda.1.end", "23:00")
        .equals("wedding.dress_code.ar", "رسمي");

    app.get("/admin/theme")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("wedding.groom.en", "Omar");

    Ok(())
}

#[laravel::test]
async fn the_link_preview_follows_the_couples_details(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.get("/").await.assert_see(
        r#"<meta property="og:description" content="الخميس ١٧ ديسمبر ٢٠٢٦ · قصر الأميري. حضوركم يكتمل به الفرح">"#,
    );

    app.patch("/admin/wedding")
        .from("/admin/theme")
        .acting_as(&admin)
        .json(new_details())
        .await
        .assert_redirect_back_without_errors();

    app.get("/")
        .await
        .assert_see(r#"<meta property="og:title" content="دعوة زفاف عمر وهدى">"#)
        .assert_see(r#"<meta property="og:description" content="الخميس ٤ مارس ٢٠٢٧ · مسجد النيلين. بانتظاركم">"#)
        .assert_dont_see("أويس");

    Ok(())
}

#[laravel::test]
async fn details_the_invitation_cannot_do_without_are_refused(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    let mut details = new_details();
    details["groom"]["ar"] = json!(null);
    details["time_zone"] = json!("Mars/Olympus");
    details["agenda"][1]["start"] = json!("8pm");
    details["agenda"][1]["map"] = json!("javascript:alert(1)");

    app.patch("/admin/wedding")
        .acting_as(&admin)
        .json(details)
        .await
        .assert_invalid(&["groom.ar", "time_zone", "agenda.1.start", "agenda.1.map"])
        .assert_valid(&["bride_family.en", "blessing.ar", "agenda.0.end"]);

    let mut details = new_details();
    details["agenda"] = json!([]);

    app.patch("/admin/wedding")
        .acting_as(&admin)
        .json(details)
        .await
        .assert_invalid(&["agenda"]);

    app.get("/").await.assert_inertia().equals("wedding.groom.en", "Owies");

    Ok(())
}

#[laravel::test]
async fn guests_cannot_change_the_details(app: Application) {
    app.patch("/admin/wedding").json(new_details()).await.assert_status(401);

    app.get("/").await.assert_inertia().equals("wedding.groom.en", "Owies");
}

#[laravel::test]
async fn only_the_couples_preview_takes_unsaved_details(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.get("/?theme=emerald")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("previewing", true);

    app.get("/")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("previewing", false);
    app.get("/?theme=emerald")
        .await
        .assert_inertia()
        .equals("previewing", false);

    Ok(())
}
