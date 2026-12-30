use app::models::{Invitation, Limits, Package, User, Wish};
use app::testing::{at, dashboard, guest_session};
use laravel::http::client::Attachment;
use laravel::model::update;
use laravel::storage;
use laravel::stream::TryStreamExt;
use laravel::testing::prelude::*;
use serde_json::json;

fn a_photo() -> Attachment {
    Attachment::fake_image("photo.png", 320, 240)
}

fn a_video() -> Attachment {
    let mut contents = b"\x00\x00\x00\x18ftypisom\x00\x00\x02\x00isomiso2".to_vec();
    contents.resize(4096, 0);

    Attachment::from_data(contents, "video.mp4")
}

fn a_voice_note() -> Attachment {
    let mut contents = b"ID3\x04\x00\x00\x00\x00\x00\x00".to_vec();
    contents.resize(4096, 0);

    Attachment::from_data(contents, "voice.mp3")
}

async fn stored(invitation: &Invitation) -> laravel::Result<usize> {
    let files: Vec<String> = storage::all_files(&format!("invitations/{}/wishes", invitation.id))?
        .try_collect()
        .await?;

    Ok(files.len())
}

/// Sends a new wish with an attachment and checks the error the server gave at `field`, or that it gave none.
async fn send(
    app: &Application,
    invitation: &Invitation,
    kind: &str,
    file: Attachment,
    field: &str,
    error: Option<&str>,
) {
    let page = app
        .post(at(invitation, "/wishes"))
        .from(&at(invitation, "/"))
        .form([("name", "Khalid"), ("message", "Mabrouk!"), ("media_kind", kind)])
        .attach("media", file)
        .follow_redirects()
        .await
        .assert_inertia();
    let key = format!("errors.{field}");
    match error {
        Some(error) => page.equals(&key, error),
        None => page.missing(&key),
    };
}

/// Lowers a package's wish limit, as the operator might for a test of their own.
async fn with_wishes(slug: &str, most: u64) -> laravel::Result<()> {
    let mut package = Package::find_by_slug(slug).await?.expect("the package exists");
    let limits = Limits {
        wishes: Some(most),
        ..package.limits.clone()
    };
    update!(package { limits }).await?;

    Ok(())
}

#[laravel::test]
async fn guests_attach_only_what_the_package_includes(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let basic = Invitation::factory().with_package("basic").create().await?;
    let premium = Invitation::factory().with_package("premium").create().await?;
    let without = Invitation::factory().create().await?;

    app.get(at(&basic, "/"))
        .await
        .assert_inertia()
        .equals("wish_media", json!(["photo"]))
        .equals("wishes_full", false);
    app.get(at(&premium, "/"))
        .await
        .assert_inertia()
        .equals("wish_media", json!(["photo", "audio", "video"]));

    send(&app, &basic, "video", a_video(), "media", Some("package")).await;
    assert_eq!(basic.wishes().count().await?, 0, "nothing is kept of a refused wish");
    assert_eq!(stored(&basic).await?, 0, "nor its file");
    send(&app, &basic, "photo", a_photo(), "media", None).await;
    assert_eq!(basic.wishes().count().await?, 1);
    assert_eq!(stored(&basic).await?, 1);

    let standard = Invitation::factory().with_package("standard").create().await?;
    app.get(at(&standard, "/"))
        .await
        .assert_inertia()
        .equals("wish_media", json!(["photo", "audio"]));
    send(&app, &standard, "video", a_video(), "media", Some("package")).await;
    send(&app, &standard, "audio", a_voice_note(), "media", None).await;
    assert_eq!(standard.wishes().count().await?, 1);

    send(&app, &premium, "video", a_video(), "media", None).await;
    send(&app, &without, "video", a_video(), "media", None).await;
    assert_eq!(premium.wishes().count().await?, 1);
    assert_eq!(without.wishes().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn an_edit_may_not_add_what_the_package_excludes(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().with_package("basic").create().await?;
    let wish = Wish::factory().for_(Wish::invitation, &invitation).create().await?;

    app.patch(at(&invitation, "/wishes/mine"))
        .from(&at(&invitation, "/"))
        .with_session(guest_session(&invitation, wish.id))
        .form([("name", "Khalid"), ("message", "Edited"), ("media_kind", "video")])
        .attach("media", a_video())
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.media", "package");
    let kept = Wish::find_or_fail(wish.id).await?;
    assert_eq!((kept.message, kept.media_path), (wish.message, None));

    Ok(())
}

#[laravel::test]
async fn new_wishes_stop_at_the_packages_limit(app: Application) -> laravel::Result<()> {
    with_wishes("basic", 3).await?;
    let invitation = Invitation::factory().with_package("basic").create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    // Every wish counts, whatever the couple did with it.
    let approved = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .approved()
        .create()
        .await?;
    Wish::factory()
        .for_(Wish::invitation, &invitation)
        .state(|wish, _| wish.status(app::models::WishStatus::Rejected).message_is_public(false))
        .create()
        .await?;
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("wishes_full", false);

    app.post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .form([("name", "Layla"), ("message", "The last place")])
        .await
        .assert_redirect_back_without_errors();
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("wishes_full", true);

    app.post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .form([("name", "Khalid"), ("message", "One too many")])
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.wish", "full");
    assert_eq!(invitation.wishes().count().await?, 3);

    // A guest who sent one may still change it.
    app.patch(at(&invitation, "/wishes/mine"))
        .from(&at(&invitation, "/"))
        .with_session(guest_session(&invitation, approved.id))
        .form([("name", "Sara"), ("message", "Edited after the limit")])
        .await
        .assert_redirect_back_without_errors();

    // A wish the couple delete frees its place.
    app.delete(dashboard(&invitation, &format!("/wishes/{}", approved.id)))
        .acting_as(&owner)
        .await
        .assert_redirect();
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("wishes_full", false);
    app.post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .form([("name", "Khalid"), ("message", "In the freed place")])
        .await
        .assert_redirect_back_without_errors();

    Ok(())
}

#[laravel::test]
async fn without_a_limit_wishes_never_fill_up(app: Application) -> laravel::Result<()> {
    with_wishes("basic", 1).await?;
    let premium = Invitation::factory().with_package("premium").create().await?;
    let without = Invitation::factory().create().await?;
    for invitation in [&premium, &without] {
        Wish::factory()
            .for_(Wish::invitation, invitation)
            .count(3)
            .create()
            .await?;
        app.get(at(invitation, "/"))
            .await
            .assert_inertia()
            .equals("wishes_full", false);
        app.post(at(invitation, "/wishes"))
            .from(&at(invitation, "/"))
            .form([("name", "Khalid"), ("message", "Mabrouk!")])
            .await
            .assert_redirect_back_without_errors();
    }

    Ok(())
}

#[laravel::test]
async fn one_invitations_wishes_never_fill_another(app: Application) -> laravel::Result<()> {
    with_wishes("basic", 2).await?;
    let full = Invitation::factory().with_package("basic").create().await?;
    let other = Invitation::factory().with_package("basic").create().await?;
    Wish::factory().for_(Wish::invitation, &full).count(2).create().await?;

    app.get(at(&full, "/"))
        .await
        .assert_inertia()
        .equals("wishes_full", true);
    app.get(at(&other, "/"))
        .await
        .assert_inertia()
        .equals("wishes_full", false);
    app.post(at(&other, "/wishes"))
        .from(&at(&other, "/"))
        .form([("name", "Khalid"), ("message", "Mabrouk!")])
        .await
        .assert_redirect_back_without_errors();

    Ok(())
}

#[laravel::test]
async fn the_wedding_the_platform_began_with_keeps_every_attachment(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    // As the migration gives it.
    laravel::db::query!(
        "INSERT INTO entitlements (invitation_id, snapshot, paid, source, note, started_at, created_at, updated_at)
         SELECT id, '{{\"slug\":\"complimentary\",\"name_ar\":\"\",\"name_en\":\"\",\"price\":0,\"limits\":{{\"themes\":null,\"looks\":true,\"music\":true,\"wish_media\":[\"photo\",\"audio\",\"video\"],\"wishes\":null,\"rsvps\":null,\"storage_megabytes\":null,\"days\":null}}}}', 0,
                'complimentary', 'x', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP
         FROM invitations"
    )
    .statement()
    .await?;
    assert!(invitation.allowance().await?.package().is_some());

    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("wish_media", json!(["photo", "audio", "video"]))
        .equals("wishes_full", false);
    send(&app, &invitation, "video", a_video(), "media", None).await;
    assert_eq!(invitation.wishes().count().await?, 1);

    Ok(())
}
