use app::models::{Entitlement, EntitlementSource, Invitation, InvitationStatus, MediaKind, User, Wish};
use app::support::photos::Photo;
use app::testing::{at, dashboard, guest_session};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::rate_limit::{self, Limit};
use laravel::storage;
use laravel::stream::TryStreamExt;
use laravel::testing::prelude::*;
use serde_json::json;

const MEGABYTE: u64 = 1024 * 1024;
/// Basic's storage.
const BASIC: u64 = 500 * MEGABYTE;
/// Standard's storage. Guests' voice notes are stored as sent, so their sizes are exact; photos are re-encoded.
const STANDARD: u64 = 2048 * MEGABYTE;

fn a_file(signature: &[u8], bytes: usize, name: &str) -> Attachment {
    let mut contents = signature.to_vec();
    contents.resize(bytes, 0);

    Attachment::from_data(contents, name)
}

fn a_voice_note_of(bytes: usize) -> Attachment {
    a_file(b"ID3\x04\x00\x00\x00\x00\x00\x00", bytes, "voice.mp3")
}

fn a_png() -> Vec<u8> {
    png_of(image::RgbImage::from_pixel(64, 48, image::Rgb([200, 150, 120])))
}

/// A picture whose every pixel differs, so its JPEG is far larger than a plain one's.
fn a_busy_png() -> Vec<u8> {
    png_of(image::RgbImage::from_fn(400, 300, |x, y| {
        image::Rgb([(x * 7 + y * 13) as u8, (x * y) as u8, (x ^ y) as u8])
    }))
}

fn png_of(picture: image::RgbImage) -> Vec<u8> {
    let mut bytes = Vec::new();
    picture
        .write_to(&mut std::io::Cursor::new(&mut bytes), image::ImageFormat::Png)
        .expect("a PNG is written");
    bytes
}

fn stored_size(png: &[u8]) -> u64 {
    Photo::prepare(png).expect("the photo is prepared").jpeg.len() as u64
}

/// Fills the invitation's storage so `free` bytes are left, with a file from before its package.
async fn leaving(invitation: &Invitation, limit: u64, free: u64) -> laravel::Result<()> {
    let used = limit - free - invitation.storage_used().await?.total();
    Wish::factory()
        .for_(Wish::invitation, invitation)
        .with_media(MediaKind::Video, "invitations/1/wishes/earlier.mp4", used)
        .create()
        .await?;

    Ok(())
}

async fn stored(invitation: &Invitation) -> laravel::Result<usize> {
    let files: Vec<String> = storage::all_files(&format!("invitations/{}/wishes", invitation.id))?
        .try_collect()
        .await?;

    Ok(files.len())
}

/// Sends a new wish, with a voice note if one is given, and checks the error at `media`, or that there was none.
async fn send(app: &Application, invitation: &Invitation, photo: Option<Attachment>, error: Option<&str>) {
    let mut request = app.post(at(invitation, "/wishes")).from(&at(invitation, "/"));
    request = match photo {
        Some(photo) => request
            .form([("name", "Khalid"), ("message", "Mabrouk!"), ("media_kind", "audio")])
            .attach("media", photo),
        None => request.form([("name", "Khalid"), ("message", "Mabrouk!")]),
    };
    let page = request.follow_redirects().await.assert_inertia();
    match error {
        Some(error) => page.equals("errors.media", error),
        None => page.equals("errors", json!({})),
    };
}

/// Replaces the guest's own attachment with a voice note, and checks the error at `media`, or that there was none.
async fn replace(app: &Application, invitation: &Invitation, wish: &Wish, photo: Attachment, error: Option<&str>) {
    let page = app
        .patch(at(invitation, "/wishes/mine"))
        .from(&at(invitation, "/"))
        .with_session(guest_session(invitation, wish.id))
        .form([("name", "Khalid"), ("message", "Edited"), ("media_kind", "audio")])
        .attach("media", photo)
        .follow_redirects()
        .await
        .assert_inertia();
    match error {
        Some(error) => page.equals("errors.media", error),
        None => page.equals("errors", json!({})),
    };
}

#[laravel::test]
async fn an_attachment_that_doesnt_fit_is_refused_and_the_wish_goes_without_it(
    app: Application,
) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().with_package("standard").create().await?;
    leaving(&invitation, STANDARD, 2 * MEGABYTE).await?;

    send(
        &app,
        &invitation,
        Some(a_voice_note_of(3 * MEGABYTE as usize)),
        Some("storage_full"),
    )
    .await;
    assert_eq!(invitation.wishes().count().await?, 1, "only the earlier file's wish");
    assert_eq!(stored(&invitation).await?, 0);

    send(&app, &invitation, None, None).await;
    assert_eq!(invitation.wishes().count().await?, 2);

    // One that fits is still taken.
    let another = Invitation::factory().with_package("standard").create().await?;
    leaving(&another, STANDARD, 2 * MEGABYTE).await?;
    send(&app, &another, Some(a_voice_note_of(MEGABYTE as usize)), None).await;
    assert_eq!(stored(&another).await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_full_invitation_offers_guests_no_attachments(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().with_package("basic").create().await?;
    leaving(&invitation, BASIC, MEGABYTE).await?;

    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("wish_media", json!(["photo"]))
        .missing("storage");

    leaving(&invitation, BASIC + MEGABYTE, MEGABYTE + 1).await?;
    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("wish_media", json!([]));

    Ok(())
}

#[laravel::test]
async fn a_replacement_no_larger_than_the_old_file_is_taken_even_over_the_limit(
    app: Application,
) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().with_package("standard").create().await?;
    let wish = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_media(MediaKind::Photo, "invitations/1/wishes/mine.png", 5000)
        .create()
        .await?;
    // Over the limit, as an earlier package could have left it.
    leaving(&invitation, STANDARD + 10 * MEGABYTE, 0).await?;

    replace(&app, &invitation, &wish, a_voice_note_of(6000), Some("storage_full")).await;
    replace(&app, &invitation, &wish, a_voice_note_of(5000), None).await;
    assert_eq!(Wish::find_or_fail(wish.id).await?.media_bytes, Some(5000));

    Ok(())
}

#[laravel::test]
async fn a_larger_replacement_counts_less_the_file_it_replaces(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().with_package("standard").create().await?;
    let wish = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_media(MediaKind::Photo, "invitations/1/wishes/mine.png", 4000)
        .create()
        .await?;
    leaving(&invitation, STANDARD, 1000).await?;

    replace(&app, &invitation, &wish, a_voice_note_of(5001), Some("storage_full")).await;
    replace(&app, &invitation, &wish, a_voice_note_of(5000), None).await;
    assert_eq!(invitation.storage_used().await?.total(), STANDARD);

    Ok(())
}

#[laravel::test]
async fn the_couples_photo_follows_the_same_rule_and_can_always_go(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().with_package("basic").create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    leaving(&invitation, BASIC, 100).await?;

    app.post(dashboard(&invitation, "/photo"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/edit"))
        .attach("photo", Attachment::from_data(a_png(), "us.png"))
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.photo", "storage_full");
    assert_eq!(Invitation::find_or_fail(invitation.id).await?.photo, None);

    // With room for it, it is taken, and a replacement counts less the old photo.
    let roomy = Invitation::factory().with_package("basic").create().await?;
    let owner = User::find_or_fail(roomy.user_id).await?;
    app.post(dashboard(&roomy, "/photo"))
        .acting_as(&owner)
        .attach("photo", Attachment::from_data(a_png(), "us.png"))
        .await
        .assert_redirect();
    let roomy = Invitation::find_or_fail(roomy.id).await?;
    leaving(&roomy, BASIC, 0).await?;
    app.post(dashboard(&roomy, "/photo"))
        .acting_as(&owner)
        .from(&dashboard(&roomy, "/edit"))
        .attach("photo", Attachment::from_data(a_png(), "again.png"))
        .await
        .assert_redirect_back_without_errors();

    // Removing it is always accepted, full or not.
    app.delete(dashboard(&roomy, "/photo"))
        .acting_as(&owner)
        .from(&dashboard(&roomy, "/edit"))
        .await
        .assert_redirect_back_without_errors();
    assert_eq!(Invitation::find_or_fail(roomy.id).await?.photo, None);

    Ok(())
}

#[laravel::test]
async fn an_upgrade_raises_the_limit(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().with_package("standard").create().await?;
    leaving(&invitation, STANDARD, 1000).await?;
    send(&app, &invitation, Some(a_voice_note_of(3000)), Some("storage_full")).await;

    app.command(&format!(
        "package:grant {} premium --paid=10 --note=Upgraded",
        invitation.slug
    ))
    .await
    .assert_successful();

    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("wish_media", json!(["photo", "audio", "video"]));
    send(&app, &invitation, Some(a_voice_note_of(3000)), None).await;

    Ok(())
}

#[laravel::test]
async fn without_a_package_or_with_a_complimentary_one_nothing_is_limited(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let unpackaged = Invitation::factory().create().await?;
    leaving(&unpackaged, 1_000 * MEGABYTE, 0).await?;
    send(&app, &unpackaged, Some(a_voice_note_of(3000)), None).await;

    let complimentary = Invitation::factory().create().await?;
    create!(Entitlement {
        invitation_id: complimentary.id,
        package_id: None::<u64>,
        snapshot: r#"{"slug":"complimentary","name_ar":"مجانية","name_en":"Complimentary","price":0,"limits":{"themes":null,"looks":true,"music":true,"wish_media":["photo","audio","video"],"wishes":null,"rsvps":null,"storage_megabytes":null,"days":null}}"#,
        paid: 0_u64,
        paid_currency: app::support::money::Unit::Usd,
        source: EntitlementSource::Complimentary,
        note: "The wedding the platform began with",
        started_at: laravel::now().timestamp(),
    })
    .await?;
    leaving(&complimentary, 1_000 * MEGABYTE, 0).await?;
    app.get(at(&complimentary, "/"))
        .await
        .assert_inertia()
        .equals("wish_media", json!(["photo", "audio", "video"]));
    send(&app, &complimentary, Some(a_voice_note_of(3000)), None).await;

    Ok(())
}

#[laravel::test]
async fn each_kind_has_its_upload_limit_in_every_package(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    for package in [None, Some("basic"), Some("premium")] {
        let mut invitation = Invitation::factory();
        if let Some(package) = package {
            invitation = invitation.with_package(package);
        }
        let allowance = invitation.create().await?.allowance().await?;

        assert_eq!(allowance.upload_limit(MediaKind::Photo), 10 * MEGABYTE);
        assert_eq!(allowance.upload_limit(MediaKind::Audio), 10 * MEGABYTE);
        assert_eq!(allowance.upload_limit(MediaKind::Video), 50 * MEGABYTE);
    }

    let invitation = Invitation::factory().create().await?;
    send(
        &app,
        &invitation,
        Some(a_voice_note_of(10 * MEGABYTE as usize + 1)),
        Some("too_large"),
    )
    .await;
    app.post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .form([("name", "Khalid"), ("message", "Mabrouk!"), ("media_kind", "video")])
        .attach(
            "media",
            a_file(
                b"\x00\x00\x00\x18ftypisom\x00\x00\x02\x00isomiso2",
                11 * MEGABYTE as usize,
                "video.mp4",
            ),
        )
        .await
        .assert_redirect_back_without_errors();

    Ok(())
}

#[laravel::test]
async fn a_guest_with_an_attachment_may_still_replace_it_on_a_full_invitation(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().with_package("basic").create().await?;
    let with_media = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_media(MediaKind::Photo, "invitations/1/wishes/mine.png", 5000)
        .create()
        .await?;
    let text_only = Wish::factory().for_(Wish::invitation, &invitation).create().await?;
    leaving(&invitation, BASIC, 0).await?;

    app.get(at(&invitation, "/"))
        .with_session(guest_session(&invitation, with_media.id))
        .await
        .assert_inertia()
        .equals("wish_media", json!(["photo"]));
    app.get(at(&invitation, "/"))
        .with_session(guest_session(&invitation, text_only.id))
        .await
        .assert_inertia()
        .equals("wish_media", json!([]));

    Ok(())
}

#[laravel::test]
async fn a_full_invitation_still_takes_text_edits_and_removals(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().with_package("basic").create().await?;
    storage::put("invitations/1/wishes/mine.png", "a photo").await?;
    let wish = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_media(MediaKind::Photo, "invitations/1/wishes/mine.png", 5000)
        .create()
        .await?;
    leaving(&invitation, BASIC + MEGABYTE, 0).await?;

    app.patch(at(&invitation, "/wishes/mine"))
        .from(&at(&invitation, "/"))
        .with_session(guest_session(&invitation, wish.id))
        .form([("name", "Khalid"), ("message", "Only the words changed")])
        .await
        .assert_redirect_back_without_errors();
    let edited = Wish::find_or_fail(wish.id).await?;
    assert_eq!(edited.message, "Only the words changed");
    assert_eq!(edited.media_bytes, Some(5000));

    app.delete(at(&invitation, "/wishes/mine/media"))
        .from(&at(&invitation, "/"))
        .with_session(guest_session(&invitation, wish.id))
        .await
        .assert_redirect_back_without_errors();
    assert_eq!(Wish::find_or_fail(wish.id).await?.media_path, None);

    Ok(())
}

#[laravel::test]
async fn a_refused_replacement_leaves_the_attachment_as_it_was(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().with_package("standard").create().await?;
    // Not yet measured, so it counts as nothing and its replacement must fit as a new file.
    let wish = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_photo("invitations/1/wishes/early.png")
        .create()
        .await?;
    leaving(&invitation, STANDARD, 1000).await?;

    replace(&app, &invitation, &wish, a_voice_note_of(2000), Some("storage_full")).await;
    let kept = Wish::find_or_fail(wish.id).await?;
    assert_eq!(kept.media_path.as_deref(), Some("invitations/1/wishes/early.png"));
    assert_eq!(kept.media_bytes, None);
    assert_eq!(stored(&invitation).await?, 0);

    replace(&app, &invitation, &wish, a_voice_note_of(1000), None).await;
    assert_eq!(Wish::find_or_fail(wish.id).await?.media_bytes, Some(1000));

    Ok(())
}

#[laravel::test]
async fn the_couples_preview_offers_no_attachments_when_full(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().with_package("basic").create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    leaving(&invitation, BASIC, 1000).await?;

    app.get(dashboard(&invitation, "/preview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("wish_media", json!([]));

    Ok(())
}

#[laravel::test]
async fn a_file_refused_for_storage_counts_no_upload(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().with_package("standard").create().await?;
    leaving(&invitation, STANDARD, 2000).await?;
    let uploads = format!("wish-media:{}:127.0.0.1", invitation.id);
    for _ in 0..29 {
        rate_limit::hit(&uploads, Limit::per_hour(30)).await?;
    }

    send(&app, &invitation, Some(a_voice_note_of(3000)), Some("storage_full")).await;
    // The hour's last upload is still there to take.
    send(&app, &invitation, Some(a_voice_note_of(1000)), None).await;
    assert_eq!(stored(&invitation).await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_larger_photo_takes_the_place_of_the_old_one_when_the_difference_fits(
    app: Application,
) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory()
        .state(|invitation, _| invitation.status(InvitationStatus::Draft))
        .with_package("basic")
        .create()
        .await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let (plain, busy) = (stored_size(&a_png()), stored_size(&a_busy_png()));
    assert!(busy > plain + 1000, "the busy photo is genuinely larger");
    app.post(dashboard(&invitation, "/photo"))
        .acting_as(&owner)
        .attach("photo", Attachment::from_data(a_png(), "plain.png"))
        .await
        .assert_redirect();
    let invitation = Invitation::find_or_fail(invitation.id).await?;
    assert_eq!(invitation.photo_bytes, Some(plain));

    // One byte short of the difference, it is refused; with exactly the difference left, it is taken.
    leaving(&invitation, BASIC, busy - plain - 1).await?;
    app.post(dashboard(&invitation, "/photo"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/edit"))
        .attach("photo", Attachment::from_data(a_busy_png(), "busy.png"))
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.photo", "storage_full");
    let id = invitation.id;
    laravel::db::query!(
        "UPDATE wishes SET media_bytes = media_bytes - 1 WHERE invitation_id = {id} AND media_kind = 'video'"
    )
    .statement()
    .await?;
    app.post(dashboard(&invitation, "/photo"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/edit"))
        .attach("photo", Attachment::from_data(a_busy_png(), "busy.png"))
        .await
        .assert_redirect_back_without_errors();
    let replaced = Invitation::find_or_fail(invitation.id).await?;
    assert_eq!(replaced.photo_bytes, Some(busy));
    assert_eq!(replaced.storage_used().await?.total(), BASIC);

    Ok(())
}
