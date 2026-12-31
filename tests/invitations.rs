use app::models::{Invitation, InvitationStatus, Rsvp, User, Wish};
use app::support::photos::Photo;
use app::testing::{at, dashboard};
use laravel::db;
use laravel::model::update;
use laravel::storage;
use laravel::testing::prelude::*;

const CREATE: &str = "/dashboard/invitations/create";

/// Production until the platform has a domain of its own: the wedding at its own domain and the platform's home.
fn with_the_moved_in_wedding() -> Application {
    app::testing::configure()
        .with_envs([
            ("INVITATION_DOMAINS", "owies-israa.test=owies-israa"),
            ("PLATFORM_HOME_INVITATION", "owies-israa"),
        ])
        .create()
}

fn with_room_for_two() -> Application {
    app::testing::configure()
        .with_env("INVITATIONS_PER_ACCOUNT", "2")
        .create()
}

#[laravel::test]
async fn a_new_customer_creates_their_first_invitation(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&customer)
        .await
        .assert_inertia()
        .component("Dashboard/Invitations")
        .equals("invitations", json!([]));
    app.get(CREATE)
        .acting_as(&customer)
        .await
        .assert_inertia()
        .component("Dashboard/CreateInvitation")
        .equals("address", "http://{slug}.localhost:8000")
        .equals("limit_reached", false);

    app.post("/dashboard/invitations")
        .acting_as(&customer)
        .from(CREATE)
        .form([("slug", "  Sara-And-Omar ")])
        .await
        .assert_redirect_to("/dashboard/invitations/sara-and-omar/edit")
        .assert_session_has("status", "invitation-created");

    let invitation = Invitation::find_by_slug("sara-and-omar").await?.expect("created");
    assert_eq!(invitation.user_id, customer.id);
    assert_eq!(invitation.wedding().groom.ar, "اسم العريس");
    assert_eq!(invitation.status, InvitationStatus::Draft);
    assert_eq!(invitation.details, None);

    // A draft is for its owner alone until it is published.
    app.get(at(&invitation, "/")).await.assert_not_found();
    app.get(dashboard(&invitation, "/preview"))
        .acting_as(&customer)
        .await
        .assert_inertia()
        .component("Invitation")
        .equals("hidden_from_guests", true);

    Ok(())
}

#[laravel::test(app = with_the_moved_in_wedding)]
async fn a_slug_must_be_free_well_formed_and_not_the_platforms(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;
    Invitation::factory()
        .state(|invitation, _| invitation.slug("taken-one"))
        .create()
        .await?;

    for (slug, error) in [
        ("taken-one", "taken"),
        ("TAKEN-ONE", "taken"),
        ("ab", "unavailable"),
        ("-edge", "unavailable"),
        ("edge-", "unavailable"),
        ("with space", "unavailable"),
        ("sara.omar", "unavailable"),
        ("سارة", "unavailable"),
        ("www", "unavailable"),
        ("create", "unavailable"),
        ("dashboard", "unavailable"),
        // Served at a domain of its own and as the platform's home, even though no row has it yet.
        ("owies-israa", "unavailable"),
    ] {
        app.post("/dashboard/invitations")
            .acting_as(&customer)
            .from(CREATE)
            .form([("slug", slug)])
            .follow_redirects()
            .await
            .assert_inertia()
            .component("Dashboard/CreateInvitation")
            .equals("errors.slug", error);
    }

    assert_eq!(customer.invitations().count().await?, 0);

    Ok(())
}

#[laravel::test(app = with_room_for_two)]
async fn an_account_owns_only_as_many_invitations_as_it_may(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;
    Invitation::factory()
        .for_(Invitation::user, &customer)
        .count(2)
        .create()
        .await?;

    app.get(CREATE)
        .acting_as(&customer)
        .await
        .assert_inertia()
        .equals("limit_reached", true);
    app.post("/dashboard/invitations")
        .acting_as(&customer)
        .from(CREATE)
        .form([("slug", "one-more")])
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.slug", "limit");
    assert!(Invitation::find_by_slug("one-more").await?.is_none());

    // The operator can still make an exception on the server.
    app.command(&format!("invitation:create one-more --owner={}", customer.email))
        .await
        .assert_error_output_contains("--force");
    assert!(Invitation::find_by_slug("one-more").await?.is_none());

    app.command(&format!(
        "invitation:create one-more --owner={} --force",
        customer.email
    ))
    .await
    .assert_successful();
    assert!(Invitation::find_by_slug("one-more").await?.is_some());

    Ok(())
}

#[laravel::test]
async fn administrators_create_no_invitations(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get(CREATE).acting_as(&admin).await.assert_forbidden();
    app.post("/dashboard/invitations")
        .acting_as(&admin)
        .form([("slug", "admins-wedding")])
        .await
        .assert_forbidden();
    assert!(Invitation::find_by_slug("admins-wedding").await?.is_none());

    Ok(())
}

#[laravel::test]
async fn deleting_an_invitation_takes_its_wishes_and_files_and_nothing_else(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let invitation = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    let photo = "wishes/to-delete.png";
    storage::put(photo, "a photo").await?;
    storage::put(&format!("share-cards/{}/card.jpg", invitation.id), "a card").await?;
    Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_photo(photo)
        .create()
        .await?;
    Rsvp::factory()
        .for_(Rsvp::invitation, &invitation)
        .count(2)
        .create()
        .await?;

    // The same owner's other invitation, and another account's, stay as they are.
    let kept = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    let kept_wish = Wish::factory().for_(Wish::invitation, &kept).create().await?;
    let kept_rsvp = Rsvp::factory().for_(Rsvp::invitation, &kept).create().await?;
    storage::put(&format!("share-cards/{}/card.jpg", kept.id), "its card").await?;
    let theirs = Invitation::factory().create().await?;
    let their_wish = Wish::factory().for_(Wish::invitation, &theirs).create().await?;

    app.get(dashboard(&invitation, "/settings"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("can_delete", true);

    app.delete(dashboard(&invitation, ""))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/settings"))
        .form([("slug", kept.slug.as_str())])
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.slug", "mismatch");
    assert!(Invitation::find_by_slug(&invitation.slug).await?.is_some());

    // With one invitation left, the owner lands on it straight away, and is told the other went.
    app.delete(dashboard(&invitation, ""))
        .acting_as(&owner)
        .form([("slug", invitation.slug.to_uppercase().as_str())])
        .await
        .assert_redirect_to(dashboard(&kept, "/overview"));

    assert!(Invitation::find_by_slug(&invitation.slug).await?.is_none());
    let id = invitation.id;
    let left = db::query!("SELECT COUNT(*) FROM wishes WHERE invitation_id = {id}")
        .scalar::<i64>()
        .await?;
    assert_eq!(left, Some(0));
    let answers = db::query!("SELECT COUNT(*) FROM rsvps WHERE invitation_id = {id}")
        .scalar::<i64>()
        .await?;
    assert_eq!(answers, Some(0));
    disk.assert_missing(photo).await;
    disk.assert_missing(&format!("share-cards/{}/card.jpg", invitation.id))
        .await;
    app.get(at(&invitation, "/")).await.assert_not_found();

    assert!(Wish::find(kept_wish.id).await?.is_some());
    assert!(Rsvp::find(kept_rsvp.id).await?.is_some());
    assert!(Invitation::find_by_slug(&kept.slug).await?.is_some());
    disk.assert_exists(&format!("share-cards/{}/card.jpg", kept.id)).await;
    assert!(Wish::find(their_wish.id).await?.is_some());
    assert!(Invitation::find_by_slug(&theirs.slug).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn only_the_owner_deletes_an_invitation(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let stranger = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;

    for user in [&stranger, &admin] {
        app.delete(dashboard(&invitation, ""))
            .acting_as(user)
            .form([("slug", invitation.slug.as_str())])
            .await
            .assert_forbidden();
    }
    assert!(Invitation::find_by_slug(&invitation.slug).await?.is_some());

    Ok(())
}

#[laravel::test(app = with_the_moved_in_wedding)]
async fn the_wedding_at_its_own_domain_is_not_deleted_from_the_dashboard(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let wedding = Invitation::factory()
        .for_(Invitation::user, &owner)
        .state(|invitation, _| invitation.slug("owies-israa"))
        .create()
        .await?;

    app.get(dashboard(&wedding, "/settings"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("can_delete", false);
    app.delete(dashboard(&wedding, ""))
        .acting_as(&owner)
        .form([("slug", "owies-israa")])
        .await
        .assert_forbidden();
    assert!(Invitation::find_by_slug("owies-israa").await?.is_some());

    Ok(())
}

#[laravel::test]
async fn invitations_are_created_only_on_the_platform(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let invitation = Invitation::factory().for_(Invitation::user, &owner).create().await?;

    app.get(at(&invitation, CREATE))
        .acting_as(&owner)
        .await
        .assert_not_found();
    app.post(at(&invitation, "/dashboard/invitations"))
        .acting_as(&owner)
        .form([("slug", "from-a-guest-host")])
        .await
        .assert_not_found();
    assert!(Invitation::find_by_slug("from-a-guest-host").await?.is_none());

    Ok(())
}

#[laravel::test]
async fn the_owner_is_told_the_invitation_went(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let gone = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    let left = Invitation::factory().for_(Invitation::user, &owner).create().await?;

    app.delete(dashboard(&gone, ""))
        .acting_as(&owner)
        .form([("slug", gone.slug.as_str())])
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Dashboard/Overview")
        .equals("invitation.slug", left.slug.as_str())
        .flash("invitation", "deleted");

    // Straight to the tab the one left opens on: a new draft's design.
    let mut also = Invitation::factory()
        .for_(Invitation::user, &owner)
        .state(|invitation, _| invitation.status(InvitationStatus::Draft))
        .create()
        .await?;
    update!(also { details: None }).await?;
    app.delete(dashboard(&left, ""))
        .acting_as(&owner)
        .form([("slug", left.slug.as_str())])
        .await
        .assert_redirect_to(dashboard(&also, "/edit"));
    let left = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    app.delete(dashboard(&left, ""))
        .acting_as(&owner)
        .form([("slug", left.slug.as_str())])
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Dashboard/Builder")
        .equals("invitation.slug", also.slug.as_str())
        .flash("invitation", "deleted");

    // With more than one left, the list says so instead.
    Invitation::factory()
        .for_(Invitation::user, &owner)
        .count(2)
        .create()
        .await?;
    app.delete(dashboard(&also, ""))
        .acting_as(&owner)
        .form([("slug", also.slug.as_str())])
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Dashboard/Invitations")
        .flash("invitation", "deleted");

    Ok(())
}

#[laravel::test]
async fn invitations_are_deleted_only_on_the_platform(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let invitation = Invitation::factory().for_(Invitation::user, &owner).create().await?;

    app.delete(at(&invitation, &dashboard(&invitation, "")))
        .acting_as(&owner)
        .form([("slug", invitation.slug.as_str())])
        .await
        .assert_not_found();
    assert!(Invitation::find_by_slug(&invitation.slug).await?.is_some());

    Ok(())
}

fn a_png() -> Vec<u8> {
    let mut bytes = Vec::new();
    image::RgbImage::from_pixel(40, 50, [200, 160, 120].into())
        .write_to(&mut std::io::Cursor::new(&mut bytes), image::ImageFormat::Png)
        .expect("a PNG is written");
    bytes
}

#[laravel::test]
async fn a_copy_has_everything_the_owner_made_and_nothing_of_the_guests(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let mut original = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    let draft = r#"{"groom":{"en":"Omar","ar":"عمر"}}"#;
    let settings = r#"{"emerald":{"palette":"plum","font":"naskh"}}"#;
    update!(original {
        theme: "emerald",
        draft: Some(draft),
        theme_settings: Some(settings),
        music: Some("hijaz"),
        takes_rsvps: true
    })
    .await?;
    let rsvp = Rsvp::factory().for_(Rsvp::invitation, &original).create().await?;
    original
        .replace_photo(&Photo::prepare(&a_png()).expect("the photo is prepared"))
        .await?;
    let photo = original.photo.clone().expect("the original has a photo");
    let wish = Wish::factory()
        .for_(Wish::invitation, &original)
        .with_photo("wishes/theirs.png")
        .create()
        .await?;
    storage::put("wishes/theirs.png", "a guest's photo").await?;

    app.get(dashboard(&original, "/settings"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("can_copy", true);

    let copied = app
        .post(dashboard(&original, "/copies"))
        .acting_as(&owner)
        .form([("slug", "Our-Second-Party")])
        .await;
    let copy = Invitation::find_by_slug("our-second-party")
        .await?
        .expect("the copy is made");
    copied.assert_redirect_to(dashboard(&copy, "/edit"));

    assert_eq!(copy.user_id, owner.id);
    assert_eq!(copy.theme, "emerald");
    assert_eq!(copy.details, original.details);
    assert_eq!(copy.draft.as_deref(), Some(draft));
    assert_eq!(copy.theme_settings.as_deref(), Some(settings));
    assert_eq!(copy.music.as_deref(), Some("hijaz"));
    assert!(copy.takes_rsvps);
    assert_eq!(copy.photo_version(), original.photo_version());

    // The photo is a file of its own; the guests' wishes and files stay with the original.
    let copied_photo = copy.photo.clone().expect("the copy has a photo");
    assert!(copied_photo.starts_with(&format!("invitations/{}/", copy.id)));
    disk.assert_exists(&copied_photo).await;
    assert_eq!(copy.wishes().count().await?, 0);
    assert!(Wish::find(wish.id).await?.is_some());
    // ...and so do their answers.
    assert_eq!(copy.rsvps().count().await?, 0);
    assert!(Rsvp::find(rsvp.id).await?.is_some());

    // A copy starts as a draft, even of a published original.
    assert_eq!(copy.status, InvitationStatus::Draft);
    app.get(at(&copy, "/")).await.assert_not_found();
    app.get(dashboard(&copy, "/preview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("theme", "emerald")
        .equals("look.palette", "plum")
        .equals("music", "hijaz")
        .equals("approved_wishes", json!([]));
    app.get(dashboard(&copy, "/photo")).acting_as(&owner).await.assert_ok();

    // Deleting the original leaves the copy whole.
    app.delete(dashboard(&original, ""))
        .acting_as(&owner)
        .form([("slug", original.slug.as_str())])
        .await
        .assert_redirect();
    disk.assert_missing(&photo).await;
    disk.assert_exists(&copied_photo).await;
    app.get(dashboard(&copy, "/photo")).acting_as(&owner).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn deleting_a_copy_leaves_the_original_whole(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let mut original = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    original
        .replace_photo(&Photo::prepare(&a_png()).expect("the photo is prepared"))
        .await?;
    let photo = original.photo.clone().expect("the original has a photo");
    let copy = original.copy_for(&owner, "the-copy").await?;

    app.delete(dashboard(&copy, ""))
        .acting_as(&owner)
        .form([("slug", "the-copy")])
        .await
        .assert_redirect();

    assert!(Invitation::find_by_slug("the-copy").await?.is_none());
    disk.assert_missing(&copy.photo.expect("the copy had a photo")).await;
    disk.assert_exists(&photo).await;
    app.get(at(&original, "/photo.jpg")).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_photo_that_cannot_be_copied_leaves_the_copy_without_one(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let owner = User::factory().create().await?;
    let mut original = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    original
        .replace_photo(&Photo::prepare(&a_png()).expect("the photo is prepared"))
        .await?;
    storage::delete(original.photo.as_deref().expect("the original has a photo")).await?;

    let copied = app
        .post(dashboard(&original, "/copies"))
        .acting_as(&owner)
        .form([("slug", "without-the-photo")])
        .await;
    let copy = Invitation::find_by_slug("without-the-photo")
        .await?
        .expect("the copy is made");
    copied.assert_redirect_to(dashboard(&copy, "/edit"));

    assert!(copy.photo.is_none());
    app.get(dashboard(&copy, "/edit"))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("photo", json!(null));

    Ok(())
}

#[laravel::test(app = with_the_moved_in_wedding)]
async fn a_copy_never_takes_an_address_the_configuration_serves(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let original = Invitation::factory().for_(Invitation::user, &owner).create().await?;

    app.post(dashboard(&original, "/copies"))
        .acting_as(&owner)
        .from(&dashboard(&original, "/settings"))
        .form([("slug", "owies-israa")])
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.slug", "unavailable");
    assert!(Invitation::find_by_slug("owies-israa").await?.is_none());

    Ok(())
}

#[laravel::test(app = with_room_for_two)]
async fn a_copy_needs_a_free_address_and_room_for_another_invitation(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let original = Invitation::factory().for_(Invitation::user, &owner).create().await?;
    let neighbour = Invitation::factory().create().await?;

    for (slug, error) in [
        (neighbour.slug.as_str(), "taken"),
        (original.slug.as_str(), "taken"),
        ("create", "unavailable"),
        ("-x-", "unavailable"),
    ] {
        app.post(dashboard(&original, "/copies"))
            .acting_as(&owner)
            .from(&dashboard(&original, "/settings"))
            .form([("slug", slug)])
            .follow_redirects()
            .await
            .assert_inertia()
            .equals("errors.slug", error);
    }

    app.post(dashboard(&original, "/copies"))
        .acting_as(&owner)
        .form([("slug", "the-second")])
        .await
        .assert_redirect();

    // Two of two: the page says so, and a third copy is refused.
    app.get(dashboard(&original, "/settings"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("can_copy", false);
    app.post(dashboard(&original, "/copies"))
        .acting_as(&owner)
        .from(&dashboard(&original, "/settings"))
        .form([("slug", "the-third")])
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.slug", "limit");
    assert!(Invitation::find_by_slug("the-third").await?.is_none());

    Ok(())
}

#[laravel::test]
async fn only_the_owner_copies_an_invitation(app: Application) -> laravel::Result<()> {
    let original = Invitation::factory().create().await?;
    let stranger = User::factory().create().await?;

    app.post(dashboard(&original, "/copies"))
        .acting_as(&stranger)
        .form([("slug", "not-theirs")])
        .await
        .assert_forbidden();
    app.post(dashboard(&original, "/copies"))
        .form([("slug", "not-theirs")])
        .await
        .assert_redirect_to("/login");
    // Even its owner can't copy it from the invitation's own host.
    let owner = User::find_or_fail(original.user_id).await?;
    app.post(at(&original, &dashboard(&original, "/copies")))
        .acting_as(&owner)
        .form([("slug", "not-theirs")])
        .await
        .assert_not_found();
    assert!(Invitation::find_by_slug("not-theirs").await?.is_none());

    Ok(())
}
