use app::models::{Invitation, User};
use app::testing::{at, dashboard};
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
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    app.get(dashboard(&invitation, "/edit"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("wedding.groom.en", "Groom's name")
        .has("wedding.agenda.0.title.ar");

    app.patch(dashboard(&invitation, "/details"))
        .from(&dashboard(&invitation, "/edit"))
        .acting_as(&owner)
        .json(new_details())
        .await
        .assert_redirect_back_without_errors();

    app.get(at(&invitation, "/"))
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

    app.get(dashboard(&invitation, "/edit"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("wedding.groom.en", "Omar");

    Ok(())
}

#[laravel::test]
async fn the_link_preview_follows_the_couples_details(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    app.get(at(&invitation, "/"))
        .await
        .assert_see(r#"<meta property="og:title" content="دعوة زفاف اسم العريس واسم العروس">"#);

    app.patch(dashboard(&invitation, "/details"))
        .from(&dashboard(&invitation, "/edit"))
        .acting_as(&owner)
        .json(new_details())
        .await
        .assert_redirect_back_without_errors();

    app.get(at(&invitation, "/"))
        .await
        .assert_see(r#"<meta property="og:title" content="دعوة زفاف عمر وهدى">"#)
        .assert_see(r#"<meta property="og:description" content="الخميس ٤ مارس ٢٠٢٧ · مسجد النيلين. بانتظاركم">"#)
        .assert_dont_see("اسم العريس");

    Ok(())
}

#[laravel::test]
async fn details_the_invitation_cannot_do_without_are_refused(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    let mut details = new_details();
    details["groom"]["ar"] = json!(null);
    details["time_zone"] = json!("Mars/Olympus");
    details["agenda"][1]["start"] = json!("8pm");
    details["agenda"][1]["map"] = json!("javascript:alert(1)");

    app.patch(dashboard(&invitation, "/details"))
        .acting_as(&owner)
        .json(details)
        .await
        .assert_invalid(&["groom.ar", "time_zone", "agenda.1.start", "agenda.1.map"])
        .assert_valid(&["bride_family.en", "blessing.ar", "agenda.0.end"]);

    let mut details = new_details();
    details["agenda"] = json!([]);

    app.patch(dashboard(&invitation, "/details"))
        .acting_as(&owner)
        .json(details)
        .await
        .assert_invalid(&["agenda"]);

    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("wedding.groom.en", "Groom's name");

    Ok(())
}

#[laravel::test]
async fn guests_cannot_change_the_details(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    app.patch(dashboard(&invitation, "/details"))
        .json(new_details())
        .await
        .assert_status(401);

    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("wedding.groom.en", "Groom's name");

    Ok(())
}

#[laravel::test]
async fn only_the_couples_preview_takes_unsaved_details(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    app.get(dashboard(&invitation, "/preview?theme=emerald"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("previewing", true);

    app.get(at(&invitation, "/"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("previewing", false);
    app.get(at(&invitation, "/?theme=emerald"))
        .await
        .assert_inertia()
        .equals("previewing", false);

    Ok(())
}

/// Words only the wedding this app was built for uses. No other invitation may ever show them.
const THE_FIRST_WEDDING: [&str; 6] = ["Owies", "أويس", "Israa", "إسراء", "قصر الأميري", "Abdellatif"];

fn assert_shows_nothing_of_the_first_wedding(page: &str) {
    for word in THE_FIRST_WEDDING {
        assert!(!page.contains(word), "the page shows `{word}`, from another wedding");
    }
}

#[laravel::test]
async fn a_new_invitation_shows_a_placeholder_for_its_couple_to_fill_in(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.command(&format!("invitation:create fresh-start --owner={}", owner.email))
        .await
        .assert_successful();
    let invitation = Invitation::find_by_slug("fresh-start")
        .await?
        .expect("the invitation was created");

    // A draft, seen by its owner alone, until they apply details of their own and publish it.
    app.get(at(&invitation, "/")).await.assert_not_found();
    let page = app.get(dashboard(&invitation, "/preview")).acting_as(&owner).await;
    page.assert_inertia()
        .equals("wedding.groom.en", "Groom's name")
        .equals("wedding.bride.ar", "اسم العروس")
        .equals("wedding.agenda.0.place.en", json!(null))
        .equals("wedding.agenda.0.map", json!(null));
    assert_shows_nothing_of_the_first_wedding(&page.text());
    assert!(
        invitation.details.is_none(),
        "nothing is applied until the owner applies it"
    );

    Ok(())
}

#[laravel::test]
async fn details_that_no_longer_read_show_the_placeholder(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let unreadable = r#"{"groom": 42}"#;
    laravel::db::query!("UPDATE invitations SET details = {unreadable}")
        .statement()
        .await?;

    let page = app.get(at(&invitation, "/")).await;
    page.assert_inertia().equals("wedding.groom.en", "Groom's name");
    assert_shows_nothing_of_the_first_wedding(&page.text());

    Ok(())
}
