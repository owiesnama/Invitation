//! Once an invitation has been published, everything its owner changes waits in its draft until they update it for
//! their guests.

use app::models::{Invitation, InvitationStatus, User};
use app::support::orphans::Survey;
use app::support::photos::Photo;
use app::testing::{at, dashboard, update_for_guests};
use laravel::http::client::Attachment;
use laravel::model::update;
use laravel::storage;
use laravel::testing::prelude::*;

fn a_png(shade: u8) -> Vec<u8> {
    let mut bytes = Vec::new();
    image::RgbImage::from_pixel(40, 50, [shade, 160, 120].into())
        .write_to(&mut std::io::Cursor::new(&mut bytes), image::ImageFormat::Png)
        .expect("a PNG is written");
    bytes
}

fn a_photo(shade: u8) -> Photo {
    Photo::prepare(&a_png(shade)).expect("the photo is prepared")
}

/// The invitation's details as the builder sends them, with the groom's name changed.
fn named(invitation: &Invitation, groom: &str) -> serde_json::Value {
    let mut details = serde_json::to_value(invitation.wedding()).expect("the details serialize");
    details["groom"] = json!({ "en": groom, "ar": groom });
    details
}

async fn change(
    app: &Application,
    invitation: &Invitation,
    path: &str,
    field: &str,
    value: &str,
) -> laravel::Result<()> {
    let owner = User::find_or_fail(invitation.user_id).await?;
    app.patch(dashboard(invitation, path))
        .acting_as(&owner)
        .from(&dashboard(invitation, "/edit"))
        .form([(field, value)])
        .await
        .assert_redirect_back_without_errors();

    Ok(())
}

async fn change_everything(app: &Application, invitation: &Invitation) -> laravel::Result<()> {
    let owner = User::find_or_fail(invitation.user_id).await?;
    change(app, invitation, "/theme", "theme", "emerald").await?;
    change(app, invitation, "/theme-settings", "palette", "plum").await?;
    change(app, invitation, "/music", "music", "hijaz").await?;
    app.post(dashboard(invitation, "/photo"))
        .acting_as(&owner)
        .from(&dashboard(invitation, "/edit"))
        .attach("photo", Attachment::from_data(a_png(20), "new.png"))
        .await
        .assert_redirect_back_without_errors();
    app.put(dashboard(invitation, "/draft"))
        .acting_as(&owner)
        .json(named(invitation, "Omar"))
        .await
        .assert_ok();

    Ok(())
}

async fn refused(app: &Application, invitation: &Invitation, problem: &str) -> laravel::Result<()> {
    let owner = User::find_or_fail(invitation.user_id).await?;
    app.post(dashboard(invitation, "/update"))
        .acting_as(&owner)
        .from(&dashboard(invitation, "/edit"))
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.update", problem);

    Ok(())
}

#[laravel::test]
async fn nothing_guests_see_changes_until_the_owner_updates_it(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let mut invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    invitation.replace_photo(&a_photo(200)).await?;
    invitation.apply_draft().await?;
    let old_photo = invitation.photo.clone().expect("a photo");
    let old_version = invitation.photo_version().expect("its version").to_string();
    let card = app::support::share_card::ShareCard::current(&invitation).await?;

    change_everything(&app, &invitation).await?;
    let waiting = Invitation::find_or_fail(invitation.id).await?;
    let new_photo = waiting.draft_photo.clone().expect("the new photo waits");
    let new_version = a_photo(20).version;

    let page = app.get(at(&invitation, "/")).await;
    page.assert_see(&format!("og-card.jpg?v={}", card.version));
    page.assert_inertia()
        .equals("theme", "gold")
        .equals("look.palette", "classic")
        .equals("music", json!(null))
        .equals("photo", format!("/photo.jpg?v={old_version}"))
        .equals("wedding.groom.en", "Groom's name");
    assert_eq!(
        app::support::share_card::ShareCard::current(&waiting).await?.version,
        card.version
    );

    // The preview and the builder show what waits; guests' version can still be asked for.
    let photo_at = |version: &str| format!("/dashboard/invitations/{}/photo?v={version}", invitation.slug);
    app.get(dashboard(&invitation, "/preview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("theme", "emerald")
        .equals("look.palette", "plum")
        .equals("music", "hijaz")
        .equals("photo", photo_at(&new_version))
        .equals("wedding.groom.en", "Omar")
        .equals("waiting_for_update", true);
    app.get(dashboard(&invitation, "/preview?published=1"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("theme", "gold")
        .equals("look.palette", "classic")
        .equals("music", json!(null))
        .equals("photo", photo_at(&old_version))
        .equals("wedding.groom.en", "Groom's name")
        .equals("waiting_for_update", false);
    for (version, path) in [(&old_version, &old_photo), (&new_version, &new_photo)] {
        let served = app
            .get(photo_at(version))
            .acting_as(&owner)
            .await
            .assert_ok()
            .bytes()
            .to_vec();
        assert_eq!(served, storage::get(path).await?.to_vec());
    }
    app.get(dashboard(&invitation, "/edit"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("active_theme", "emerald")
        .equals("guests_theme", "gold")
        .equals("waits_for_update", true)
        .equals("pending", json!(["theme", "looks", "music", "photo", "details"]));

    update_for_guests(&app, &invitation).await?;

    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("theme", "emerald")
        .equals("look.palette", "plum")
        .equals("music", "hijaz")
        .equals("photo", format!("/photo.jpg?v={new_version}"))
        .equals("wedding.groom.en", "Omar");
    let updated = Invitation::find_or_fail(invitation.id).await?;
    assert!(updated.pending_changes().is_empty());
    assert!(updated.draft.is_none() && updated.draft_theme.is_none() && updated.draft_photo.is_none());
    disk.assert_missing(&old_photo).await;
    disk.assert_exists(&new_photo).await;
    disk.assert_exists(&app::support::share_card::ShareCard::current(&updated).await?.path())
        .await;
    disk.assert_missing(&card.path()).await;

    Ok(())
}

#[laravel::test]
async fn discarding_lets_go_of_everything_that_waits(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    change_everything(&app, &invitation).await?;
    let waiting = Invitation::find_or_fail(invitation.id).await?;
    let pending = waiting.draft_photo.clone().expect("the photo waits");

    app.delete(dashboard(&invitation, "/draft"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/edit"))
        .await
        .assert_redirect_back_without_errors();

    disk.assert_missing(&pending).await;
    app.get(dashboard(&invitation, "/edit"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("active_theme", "gold")
        .equals("look.palette", "classic")
        .equals("music", json!(null))
        .equals("photo", json!(null))
        .equals("draft", json!(null))
        .equals("pending", json!([]));

    Ok(())
}

#[laravel::test]
async fn a_change_taken_back_by_hand_waits_for_nothing(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let mut invitation = Invitation::factory().create().await?;
    invitation.replace_photo(&a_photo(200)).await?;
    invitation.apply_draft().await?;
    let photo = invitation.photo.clone().expect("a photo");

    for (path, field, there, back) in [
        ("/theme", "theme", "emerald", "gold"),
        ("/theme-settings", "palette", "night", "classic"),
        ("/music", "music", "ajam", "nahawand"),
    ] {
        change(&app, &invitation, path, field, there).await?;
        assert_eq!(
            Invitation::find_or_fail(invitation.id).await?.pending_changes().len(),
            1
        );
        change(&app, &invitation, path, field, back).await?;
        assert!(
            Invitation::find_or_fail(invitation.id)
                .await?
                .pending_changes()
                .is_empty(),
            "{path}"
        );
    }

    // Guests' own photo, chosen again, is no change, and its file is never deleted as one replaced.
    invitation.replace_photo(&a_photo(20)).await?;
    invitation.replace_photo(&a_photo(200)).await?;
    assert!(invitation.pending_changes().is_empty());
    invitation.discard_draft().await?;
    assert!(storage::exists(&photo).await?);

    Ok(())
}

#[laravel::test]
async fn a_pending_photo_is_counted_kept_from_prune_and_deleted_when_replaced(
    _app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let mut invitation = Invitation::factory().create().await?;
    invitation.replace_photo(&a_photo(200)).await?;
    invitation.apply_draft().await?;
    let (live, live_bytes) = (
        invitation.photo.clone().expect("a photo"),
        invitation.photo_bytes.expect("its size"),
    );

    // Both are stored until the update, so both count.
    invitation.replace_photo(&a_photo(20)).await?;
    let first = invitation.draft_photo.clone().expect("it waits");
    let first_bytes = invitation.draft_photo_bytes.expect("its size");
    assert_eq!(invitation.storage_used().await?.photos, live_bytes + first_bytes);
    assert_eq!(invitation.photo_bytes_replaced(), Some(first_bytes));

    invitation.replace_photo(&a_photo(90)).await?;
    let second = invitation.draft_photo.clone().expect("it waits");
    disk.assert_missing(&first).await;
    let survey = Survey::take().await?;
    assert!(
        survey.orphans.is_empty() && survey.unsettled.is_empty(),
        "prune takes neither photo for an orphan: {:?} {:?}",
        survey.orphans,
        survey.unsettled
    );

    // A removal frees nothing of the live photo until guests stop seeing it.
    invitation.remove_photo().await?;
    disk.assert_missing(&second).await;
    disk.assert_exists(&live).await;
    assert_eq!(invitation.storage_used().await?.photos, live_bytes);
    assert_eq!(invitation.pending_changes(), ["photo"]);
    invitation.apply_draft().await?;
    disk.assert_missing(&live).await;
    assert_eq!(invitation.storage_used().await?.photos, 0);

    Ok(())
}

#[laravel::test]
async fn a_copy_starts_with_what_waits_in_the_original(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    change_everything(&app, &invitation).await?;
    let original = Invitation::find_or_fail(invitation.id).await?;

    let copy = original.copy_for(&owner, "our-second-party").await?;

    // It is a draft, whose changes wait for nobody, so nothing of it is pending but the unapplied details.
    assert_eq!((copy.theme.as_str(), copy.music.as_deref()), ("emerald", Some("hijaz")));
    assert_eq!(copy.chosen_looks()["emerald"].palette.as_deref(), Some("plum"));
    assert_eq!(copy.pending_changes(), ["details"]);
    let photo = copy.photo.clone().expect("a photo of its own");
    assert!(photo.starts_with(&format!("invitations/{}/", copy.id)));
    assert_eq!(copy.photo_bytes, original.draft_photo_bytes);

    // Deleting the original takes its pending photo with it, and leaves the copy's.
    app.delete(dashboard(&original, ""))
        .acting_as(&owner)
        .form([("slug", original.slug.as_str())])
        .await
        .assert_redirect();
    disk.assert_missing(original.draft_photo.as_deref().expect("it waited"))
        .await;
    disk.assert_exists(&photo).await;

    Ok(())
}

#[laravel::test]
async fn what_the_package_excludes_may_be_tried_but_never_reaches_guests(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().with_package("basic").create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    change(&app, &invitation, "/theme-settings", "palette", "night").await?;
    refused(&app, &invitation, "looks").await?;
    app.get(dashboard(&invitation, "/preview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("look.palette", "night");
    change(&app, &invitation, "/theme-settings", "palette", "classic").await?;

    change(&app, &invitation, "/music", "music", "ajam").await?;
    refused(&app, &invitation, "music").await?;
    app.get(dashboard(&invitation, "/preview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("music", "ajam");
    change(&app, &invitation, "/music", "music", "none").await?;

    change(&app, &invitation, "/theme", "theme", "emerald").await?;
    refused(&app, &invitation, "theme").await?;
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("theme", "gold")
        .equals("look.palette", "classic")
        .equals("music", "none");

    // Nor does publishing again let it through.
    app.delete(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .await
        .assert_redirect();
    app.post(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/overview"))
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.publication", "theme");

    change(&app, &invitation, "/theme", "theme", "minimal").await?;
    app.post(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .await
        .assert_redirect_to(dashboard(&invitation, "/overview"));
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("theme", "minimal");

    Ok(())
}

#[laravel::test]
async fn what_guests_already_have_never_stops_an_update(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let mut invitation = Invitation::factory().with_package("basic").create().await?;
    // As after a package that included them ended and a smaller one took its place.
    update!(invitation {
        theme: "emerald",
        theme_settings: Some(r#"{"emerald":{"palette":"plum","font":null}}"#),
        music: Some("hijaz")
    })
    .await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    app.put(dashboard(&invitation, "/draft"))
        .acting_as(&owner)
        .json(named(&invitation, "Omar"))
        .await
        .assert_ok();
    update_for_guests(&app, &invitation).await?;

    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("wedding.groom.en", "Omar")
        .equals("music", "none");

    Ok(())
}

#[laravel::test]
async fn unfinished_details_hold_back_the_whole_update(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().with_package("standard").create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let mut unfinished = named(&invitation, "Omar");
    unfinished["bride"] = json!({ "en": null, "ar": null });
    change(&app, &invitation, "/theme", "theme", "emerald").await?;
    app.put(dashboard(&invitation, "/draft"))
        .acting_as(&owner)
        .json(unfinished)
        .await
        .assert_json(json!({ "missing": ["bride.ar", "bride.en"] }));

    refused(&app, &invitation, "draft").await?;
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("theme", "gold")
        .equals("wedding.groom.en", "Groom's name");
    // The preview has the placeholder's name where one is missing.
    app.get(dashboard(&invitation, "/preview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("wedding.groom.en", "Omar")
        .equals("wedding.bride.en", "Bride's name");

    app.delete(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .await
        .assert_redirect();
    app.get(dashboard(&invitation, "/overview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("next_step", "details")
        .equals("publishing_problems", json!(["draft"]));

    Ok(())
}

#[laravel::test]
async fn a_new_invitation_is_published_with_its_finished_draft_in_one_step(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let mut invitation = Invitation::factory()
        .state(|invitation, _| invitation.status(InvitationStatus::Draft).details(None::<String>))
        .with_package("standard")
        .create()
        .await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let mut details = named(&invitation, "Omar");

    // Before publishing, its design changes at once: nobody else sees it.
    change(&app, &invitation, "/theme", "theme", "emerald").await?;
    invitation.refresh().await?;
    assert_eq!((invitation.theme.as_str(), &invitation.draft_theme), ("emerald", &None));
    refused(&app, &invitation, "not_published").await?;

    details["day"] = json!(null);
    for (day, opens) in [(json!(null), "/edit"), (json!("2028-03-04"), "/overview")] {
        details["day"] = day;
        app.put(dashboard(&invitation, "/draft"))
            .acting_as(&owner)
            .json(details.clone())
            .await
            .assert_ok();
        app.get(dashboard(&invitation, ""))
            .acting_as(&owner)
            .await
            .assert_redirect_to(dashboard(&invitation, opens));
    }

    app.post(dashboard(&invitation, "/publication"))
        .acting_as(&owner)
        .await
        .assert_redirect_to(dashboard(&invitation, "/overview"));
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("theme", "emerald")
        .equals("wedding.groom.en", "Omar")
        .equals("wedding.day", "2028-03-04");

    // From then on its details wait for an update like the rest.
    app.patch(dashboard(&invitation, "/details"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/edit"))
        .json(named(&invitation, "Khalid"))
        .await
        .assert_status(422)
        .assert_invalid(&["details"]);
    assert_eq!(
        Invitation::find_or_fail(invitation.id)
            .await?
            .wedding()
            .names()
            .first
            .en,
        "Omar"
    );

    Ok(())
}

#[laravel::test]
async fn only_its_owner_updates_an_invitation(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let stranger = User::factory().create().await?;
    change(&app, &invitation, "/theme", "theme", "emerald").await?;

    app.post(dashboard(&invitation, "/update"))
        .acting_as(&stranger)
        .await
        .assert_forbidden();
    app.post(dashboard(&invitation, "/update"))
        .await
        .assert_redirect_to("/login");
    assert_eq!(Invitation::find_or_fail(invitation.id).await?.theme, "gold");

    Ok(())
}
