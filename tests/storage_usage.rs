use app::models::{Entitlement, EntitlementSource, Invitation, InvitationStatus, MediaKind, StorageUsed, User, Wish};
use app::support::photos::Photo;
use app::testing::{at, dashboard, guest_session};
use laravel::db;
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::prelude::*;

const MEGABYTE: u64 = 1024 * 1024;
/// Basic's storage.
const BASIC: u64 = 500 * MEGABYTE;

fn a_file(signature: &[u8], bytes: usize, name: &str) -> Attachment {
    let mut contents = signature.to_vec();
    contents.resize(bytes, 0);

    Attachment::from_data(contents, name)
}

fn a_photo() -> Attachment {
    Attachment::from_data(a_png(), "photo.png")
}

/// What a guest's photo takes once stored: the JPEG it is re-encoded as.
fn a_stored_photo() -> u64 {
    Photo::prepare(&a_png()).expect("the photo is prepared").jpeg.len() as u64
}

fn a_voice_note() -> Attachment {
    a_file(b"ID3\x04\x00\x00\x00\x00\x00\x00", 5000, "voice.mp3")
}

fn a_video() -> Attachment {
    a_file(b"\x00\x00\x00\x18ftypisom\x00\x00\x02\x00isomiso2", 7000, "video.mp4")
}

fn a_png() -> Vec<u8> {
    let mut bytes = Vec::new();
    image::RgbImage::from_pixel(64, 48, image::Rgb([200, 150, 120]))
        .write_to(&mut std::io::Cursor::new(&mut bytes), image::ImageFormat::Png)
        .expect("a PNG is written");
    bytes
}

async fn send(app: &Application, invitation: &Invitation, kind: &str, media: Attachment) -> Wish {
    app.post(at(invitation, "/wishes"))
        .from(&at(invitation, "/"))
        .form([("name", "Khalid"), ("message", "Mabrouk!"), ("media_kind", kind)])
        .attach("media", media)
        .await
        .assert_redirect_back_without_errors();

    invitation
        .wishes()
        .order_by(Wish::id.desc())
        .first()
        .await
        .expect("the wishes are read")
        .expect("the wish was stored")
}

#[laravel::test]
async fn each_attachment_records_the_size_it_is_stored_at(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;

    for (kind, media, bytes) in [
        ("photo", a_photo(), a_stored_photo()),
        ("audio", a_voice_note(), 5000),
        ("video", a_video(), 7000),
    ] {
        let wish = send(&app, &invitation, kind, media).await;
        let path = wish.media_path.expect("the attachment was stored");

        assert_eq!(wish.media_bytes, Some(bytes), "{kind}");
        assert_eq!(storage::size(&path).await?, bytes);
        disk.assert_exists(&path).await;
    }

    assert_eq!(
        invitation.storage_used().await?,
        StorageUsed {
            photos: a_stored_photo(),
            audio: 5000,
            video: 7000
        }
    );

    Ok(())
}

#[laravel::test]
async fn a_replaced_attachment_counts_the_new_one_and_a_removed_one_nothing(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    let wish = send(&app, &invitation, "photo", a_photo()).await;

    app.patch(at(&invitation, "/wishes/mine"))
        .from(&at(&invitation, "/"))
        .with_session(guest_session(&invitation, wish.id))
        .form([("name", "Khalid"), ("message", "Edited"), ("media_kind", "video")])
        .attach("media", a_video())
        .await
        .assert_redirect_back_without_errors();
    assert_eq!(Wish::find_or_fail(wish.id).await?.media_bytes, Some(7000));

    // Editing only the text keeps the size with the file.
    app.patch(at(&invitation, "/wishes/mine"))
        .from(&at(&invitation, "/"))
        .with_session(guest_session(&invitation, wish.id))
        .form([("name", "Khalid"), ("message", "Edited again")])
        .await
        .assert_redirect_back_without_errors();
    assert_eq!(invitation.storage_used().await?.video, 7000);

    app.delete(at(&invitation, "/wishes/mine/media"))
        .from(&at(&invitation, "/"))
        .with_session(guest_session(&invitation, wish.id))
        .await
        .assert_redirect_back();
    assert_eq!(Wish::find_or_fail(wish.id).await?.media_bytes, None);
    assert_eq!(invitation.storage_used().await?.total(), 0);

    Ok(())
}

#[laravel::test]
async fn the_couples_photo_counts_its_stored_jpeg(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.status(InvitationStatus::Draft))
        .create()
        .await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let png = a_png();
    let sent = png.len() as u64;

    app.post(dashboard(&invitation, "/photo"))
        .acting_as(&owner)
        .attach("photo", Attachment::from_data(png, "us.png"))
        .await
        .assert_redirect();

    let saved = Invitation::find_or_fail(invitation.id).await?;
    let path = saved.photo.clone().expect("the photo is stored");
    let stored = storage::size(&path).await?;
    assert_eq!(saved.photo_bytes, Some(stored));
    assert_ne!(stored, sent, "the JPEG it was stored as, not the upload");
    assert_eq!(saved.storage_used().await?.photos, stored);
    disk.assert_exists(&path).await;

    app.delete(dashboard(&invitation, "/photo"))
        .acting_as(&owner)
        .await
        .assert_redirect();
    let removed = Invitation::find_or_fail(invitation.id).await?;
    assert_eq!(removed.photo_bytes, None);
    assert_eq!(removed.storage_used().await?.total(), 0);

    Ok(())
}

#[laravel::test]
async fn a_copy_keeps_the_size_of_its_photo(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let mut original = Invitation::factory().create().await?;
    let owner = User::find_or_fail(original.user_id).await?;
    original
        .replace_photo(&Photo::prepare(&a_png()).expect("the photo is prepared"))
        .await?;
    original.apply_draft().await?;

    app.post(dashboard(&original, "/copies"))
        .acting_as(&owner)
        .form([("slug", "our-second-party")])
        .await
        .assert_redirect();

    let copy = Invitation::find_by_slug("our-second-party")
        .await?
        .expect("the copy is made");
    let path = copy.photo.clone().expect("the copy has a photo");
    assert!(original.photo_bytes.is_some());
    assert_eq!(copy.photo_bytes, original.photo_bytes);
    assert_eq!(copy.photo_bytes, Some(storage::size(&path).await?));

    Ok(())
}

#[laravel::test]
async fn files_not_yet_measured_count_as_nothing(_app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_photo("wishes/early.png")
        .create()
        .await?;
    Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_media(MediaKind::Audio, "wishes/early.webm", 1200)
        .create()
        .await?;

    assert_eq!(
        invitation.storage_used().await?,
        StorageUsed {
            photos: 0,
            audio: 1200,
            video: 0
        }
    );

    Ok(())
}

async fn with_videos_of(megabytes: u64, invitation: &Invitation) -> laravel::Result<()> {
    Wish::factory()
        .for_(Wish::invitation, invitation)
        .with_media(MediaKind::Video, "invitations/1/wishes/a.mp4", megabytes * MEGABYTE)
        .create()
        .await?;

    Ok(())
}

#[laravel::test]
async fn the_couple_see_their_usage_against_the_packages_storage(app: Application) -> laravel::Result<()> {
    let mut invitation = Invitation::factory().with_package("basic").create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    update!(invitation {
        photo: Some("invitations/1/photo-ab.jpg"),
        photo_bytes: Some(2 * MEGABYTE)
    })
    .await?;
    Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_media(MediaKind::Audio, "invitations/1/wishes/a.mp3", 3 * MEGABYTE)
        .create()
        .await?;
    with_videos_of(95, &invitation).await?;

    app.get(dashboard(&invitation, "/package"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Dashboard/Package")
        .equals(
            "storage",
            json!({
                "used": 100 * MEGABYTE,
                "by_kind": { "photos": 2 * MEGABYTE, "audio": 3 * MEGABYTE, "video": 95 * MEGABYTE },
                "limit": BASIC,
                "allowed_media": ["photo"],
                "near_limit": false,
                "full": false,
                "retention": false,
                "removal": null,
            }),
        );

    Ok(())
}

/// Checks what the invitation's page says of its storage being near the limit and full.
async fn assert_storage(app: &Application, invitation: &Invitation, owner: &User, near_limit: bool, full: bool) {
    app.get(dashboard(invitation, "/package"))
        .acting_as(owner)
        .await
        .assert_inertia()
        .equals("storage.near_limit", near_limit)
        .equals("storage.full", full);
}

#[laravel::test]
async fn the_couple_are_told_from_80_percent_and_when_full(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().with_package("basic").create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    with_videos_of(399, &invitation).await?;
    assert_storage(&app, &invitation, &owner, false, false).await;

    with_videos_of(1, &invitation).await?;
    assert_storage(&app, &invitation, &owner, true, false).await;

    // Full is less than a megabyte left.
    with_videos_of(99, &invitation).await?;
    assert_storage(&app, &invitation, &owner, true, false).await;
    let id = invitation.id;
    db::query!("UPDATE wishes SET media_bytes = media_bytes + 1 WHERE invitation_id = {id}")
        .statement()
        .await?;
    assert_storage(&app, &invitation, &owner, false, true).await;

    Ok(())
}

#[laravel::test]
async fn without_a_limit_the_couple_see_their_usage_alone(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    with_videos_of(6000, &invitation).await?;

    app.get(dashboard(&invitation, "/package"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("storage.used", 6000 * MEGABYTE)
        .equals("storage.limit", json!(null))
        .equals("storage.near_limit", false)
        .equals("storage.full", false);

    Ok(())
}

#[laravel::test]
async fn the_operator_sees_each_invitations_usage(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().with_package("standard").create().await?;
    with_videos_of(312, &invitation).await?;

    app.command("package:list")
        .await
        .assert_successful()
        .assert_output_contains(&invitation.slug)
        .assert_output_contains("312 MB of 2 GB");

    // A few small files never read as nothing.
    let small = Invitation::factory().with_package("basic").create().await?;
    Wish::factory()
        .for_(Wish::invitation, &small)
        .with_media(MediaKind::Photo, "invitations/1/wishes/small.png", 3000)
        .create()
        .await?;
    app.command("package:list")
        .await
        .assert_successful()
        .assert_output_contains("3 KB of 500 MB");

    Ok(())
}

#[laravel::test]
async fn deleting_a_wish_from_the_dashboard_frees_its_storage(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().with_package("basic").create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let wish = send(&app, &invitation, "photo", a_photo()).await;
    app.get(dashboard(&invitation, "/package"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("storage.used", a_stored_photo());

    app.delete(dashboard(&invitation, &format!("/wishes/{}", wish.id)))
        .acting_as(&owner)
        .await
        .assert_redirect();

    app.get(dashboard(&invitation, "/package"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("storage.used", 0)
        .equals("storage.by_kind.photos", 0);

    Ok(())
}

#[laravel::test]
async fn a_complimentary_invitation_has_no_storage_limit(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    create!(Entitlement {
        invitation_id: invitation.id,
        package_id: None::<u64>,
        snapshot: r#"{"slug":"complimentary","name_ar":"مجانية","name_en":"Complimentary","price":0,"limits":{"themes":null,"looks":true,"music":true,"wish_media":["photo","audio","video"],"wishes":null,"rsvps":null,"storage_megabytes":null,"days":null}}"#,
        paid: 0_u64,
        paid_currency: app::support::money::Unit::Usd,
        source: EntitlementSource::Complimentary,
        note: "The wedding the platform began with",
        started_at: laravel::now().timestamp(),
    })
    .await?;
    with_videos_of(6000, &invitation).await?;

    app.get(dashboard(&invitation, "/package"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("storage.limit", json!(null))
        .equals("storage.full", false)
        .equals("storage.allowed_media", json!(["photo", "audio", "video"]));

    Ok(())
}

#[laravel::test]
async fn the_storage_panels_links_are_44_pixels_high(_app: Application) -> laravel::Result<()> {
    // A tag's name ends at a space or a line break, so `<aside` or `<abbr` is never taken for a link.
    let panel =
        std::fs::read_to_string("resources/js/pages/Dashboard/lifecycle/StoragePanel.vue")?.replace("<a\n", "<a ");

    let links: Vec<&str> = panel
        .split("<a ")
        .skip(1)
        .filter_map(|tag| tag.split_once('>').map(|(attributes, _)| attributes))
        .collect();
    assert!(!links.is_empty(), "the storage panel has no link to the package panel");
    for link in links {
        assert!(
            link.contains("min-h-11"),
            "a link in the storage panel is under 44 px: <a{link}>"
        );
    }

    Ok(())
}
