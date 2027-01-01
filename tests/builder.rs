use app::models::{Invitation, User};
use app::support::share_card::ShareCard;
use app::testing::{at, dashboard};
use laravel::storage;
use laravel::testing::prelude::*;

/// What an owner might have typed so far: a groom without a bride, no day, and an agenda item with no time.
fn unfinished() -> serde_json::Value {
    json!({
        "groom": { "en": "Omar", "ar": "عمر" },
        "bride": { "en": null, "ar": null },
        "groom_family": { "en": null, "ar": null },
        "bride_family": { "en": null, "ar": null },
        "title": { "en": null, "ar": "حفل زفافنا" },
        "invite": { "en": null, "ar": null },
        "blessing": { "en": null, "ar": null },
        "closing": { "en": null, "ar": null },
        "day": null,
        "time_zone": "Africa/Khartoum",
        "agenda": [
            {
                "title": { "en": "Dinner", "ar": "العشاء" },
                "start": null,
                "end": null,
                "place": { "en": null, "ar": null },
                "address": { "en": null, "ar": null },
                "map": null,
            },
        ],
        "dress_code": { "en": null, "ar": null },
        "rsvp_by": { "en": null, "ar": null },
    })
}

/// The same draft, finished.
fn finished() -> serde_json::Value {
    let mut details = unfinished();
    details["bride"] = json!({ "en": "Huda", "ar": "هدى" });
    details["day"] = json!("2027-03-04");
    details["agenda"][0]["start"] = json!("20:30");
    details
}

#[laravel::test]
async fn the_builder_shows_the_applied_details_and_any_draft(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    app.get(dashboard(&invitation, "/edit"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Dashboard/Builder")
        .equals("wedding.groom.en", "Groom's name")
        .equals("draft", json!(null))
        .equals("missing", json!(null))
        .equals("placeholder.groom.ar", "اسم العريس")
        .has("themes.0.slug");

    // Old links to the theme page still arrive.
    app.get(dashboard(&invitation, "/theme"))
        .acting_as(&owner)
        .await
        .assert_redirect_to(dashboard(&invitation, "/edit"));

    Ok(())
}

#[laravel::test]
async fn an_unfinished_draft_is_kept_and_guests_never_see_it(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    app.put(dashboard(&invitation, "/draft"))
        .acting_as(&owner)
        .header("accept", "application/json")
        .json(unfinished())
        .await
        .assert_ok()
        .assert_json(json!({ "missing": ["bride.ar", "bride.en", "day", "agenda.0.start"] }));

    app.get(dashboard(&invitation, "/edit"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("draft.groom.ar", "عمر")
        .equals("draft.bride.ar", json!(null))
        .equals("draft.day", json!(null))
        .equals("missing", json!(["bride.ar", "bride.en", "day", "agenda.0.start"]))
        .equals("wedding.groom.ar", "اسم العريس");

    // Guests, the share card and the dashboard's own pages still show the applied details.
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("wedding.groom.ar", "اسم العريس");
    app.get(dashboard(&invitation, "/overview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("invitation.names.0", "اسم العريس");

    Ok(())
}

#[laravel::test]
async fn a_draft_still_keeps_to_every_rule_but_required(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    let mut draft = unfinished();
    draft["time_zone"] = json!("Mars/Olympus");
    draft["agenda"][0]["start"] = json!("8pm");
    draft["agenda"][0]["map"] = json!("javascript:alert(1)");
    draft["groom"]["ar"] = json!("ع".repeat(121));

    app.put(dashboard(&invitation, "/draft"))
        .acting_as(&owner)
        .header("accept", "application/json")
        .json(draft)
        .await
        .assert_status(422)
        .assert_invalid(&["time_zone", "agenda.0.start", "agenda.0.map", "groom.ar"]);

    assert!(Invitation::find_or_fail(invitation.id).await?.draft.is_none());

    Ok(())
}

#[laravel::test]
async fn applying_publishes_a_finished_draft_and_lets_it_go(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    app.put(dashboard(&invitation, "/draft"))
        .acting_as(&owner)
        .header("accept", "application/json")
        .json(unfinished())
        .await
        .assert_ok();

    // An unfinished draft can't be applied, and nothing changes for guests.
    app.patch(dashboard(&invitation, "/details"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/edit"))
        .json(unfinished())
        .await
        .assert_status(422)
        .assert_invalid(&["bride.ar", "bride.en", "day", "agenda.0.start"]);
    let kept = Invitation::find_or_fail(invitation.id).await?;
    assert!(kept.draft.is_some());
    assert_eq!(kept.wedding().names().first.ar, "اسم العريس");

    app.put(dashboard(&invitation, "/draft"))
        .acting_as(&owner)
        .header("accept", "application/json")
        .json(finished())
        .await
        .assert_json(json!({ "missing": [] }));
    app.patch(dashboard(&invitation, "/details"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/edit"))
        .json(finished())
        .await
        .assert_redirect_back_without_errors();

    let applied = Invitation::find_or_fail(invitation.id).await?;
    assert!(applied.draft.is_none());
    assert_eq!(applied.wedding().names().second.expect("a bride").ar, "هدى");
    let theme = applied.active_theme();
    let card = ShareCard::of(
        applied.id,
        &theme,
        &applied.wedding(),
        &applied.look(&theme, &applied.allowance().await?),
    )?;
    disk.assert_exists(&card.path()).await;
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("wedding.bride.ar", "هدى");

    Ok(())
}

#[laravel::test]
async fn a_draft_can_be_discarded(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    app.put(dashboard(&invitation, "/draft"))
        .acting_as(&owner)
        .header("accept", "application/json")
        .json(unfinished())
        .await
        .assert_ok();
    app.delete(dashboard(&invitation, "/draft"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/edit"))
        .await
        .assert_redirect_back();

    assert!(Invitation::find_or_fail(invitation.id).await?.draft.is_none());

    Ok(())
}

#[laravel::test]
async fn only_the_owner_keeps_a_draft(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let stranger = User::factory().create().await?;

    app.get(dashboard(&invitation, "/edit"))
        .acting_as(&stranger)
        .await
        .assert_forbidden();
    app.put(dashboard(&invitation, "/draft"))
        .acting_as(&stranger)
        .header("accept", "application/json")
        .json(unfinished())
        .await
        .assert_forbidden();
    assert!(Invitation::find_or_fail(invitation.id).await?.draft.is_none());

    app.put(dashboard(&invitation, "/draft"))
        .acting_as(&owner)
        .header("accept", "application/json")
        .json(unfinished())
        .await
        .assert_ok();
    app.delete(dashboard(&invitation, "/draft"))
        .acting_as(&stranger)
        .await
        .assert_forbidden();
    assert!(Invitation::find_or_fail(invitation.id).await?.draft.is_some());

    // Guests have no builder at all.
    app.put(at(&invitation, &dashboard(&invitation, "/draft")))
        .json(unfinished())
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_owner_chooses_the_music_or_none(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    // Every invitation made before the choice keeps playing the first piece.
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("music", json!(null));

    for (music, stored) in [
        ("ajam", json!("ajam")),
        ("hijaz", json!("hijaz")),
        ("music-box", json!("music-box")),
        ("none", json!("none")),
        ("nahawand", json!(null)),
    ] {
        app.patch(dashboard(&invitation, "/music"))
            .acting_as(&owner)
            .from(&dashboard(&invitation, "/edit"))
            .form([("music", music)])
            .await
            .assert_redirect_back_without_errors();

        app.get(at(&invitation, "/"))
            .await
            .assert_inertia()
            .equals("music", stored.clone());
        app.get(dashboard(&invitation, "/edit"))
            .acting_as(&owner)
            .await
            .assert_inertia()
            .equals("music", stored);
    }

    app.patch(dashboard(&invitation, "/music"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/edit"))
        .form([("music", "a-song.mp3")])
        .await
        .assert_redirect_back_with_errors(&["music"]);

    Ok(())
}
