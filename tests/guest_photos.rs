use std::io::Cursor;

use app::models::{Invitation, MediaKind, User, Wish};
use app::support::photos::Photo;
use app::testing::{at, dashboard, guest_session, sideways, sideways_jpeg};
use image::{ImageFormat, RgbImage};
use laravel::http::client::Attachment;
use laravel::rate_limit::{self, Limit};
use laravel::storage;
use laravel::stream::TryStreamExt;
use laravel::testing::prelude::*;
use serde_json::json;

const MEGABYTE: usize = 1024 * 1024;

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    RgbImage::from_fn(width, height, |x, y| [(x % 256) as u8, (y % 256) as u8, 128].into())
        .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
        .expect("a PNG is written");
    bytes
}

/// A file that starts as a PNG does and holds nothing that decodes.
fn not_a_photo(bytes: usize) -> Attachment {
    let mut contents = b"\x89PNG\r\n\x1a\n".to_vec();
    contents.resize(bytes, 7);

    Attachment::from_data(contents, "photo.png")
}

async fn stored(invitation: &Invitation) -> laravel::Result<Vec<String>> {
    storage::all_files(&format!("invitations/{}/wishes", invitation.id))?
        .try_collect()
        .await
}

/// Sends a new wish with a photo and returns the page it comes back to.
async fn send(app: &Application, invitation: &Invitation, photo: Attachment) -> laravel::inertia::AssertablePage {
    app.post(at(invitation, "/wishes"))
        .from(&at(invitation, "/"))
        .form([("name", "Khalid"), ("message", "Mabrouk!"), ("media_kind", "photo")])
        .attach("media", photo)
        .follow_redirects()
        .await
        .assert_inertia()
}

#[laravel::test]
async fn a_guests_photo_is_stored_upright_scaled_and_without_where_it_was_taken(
    app: Application,
) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    let sent = sideways_jpeg(2400, 1800);

    send(&app, &invitation, Attachment::from_data(sent.clone(), "IMG_0001.JPG"))
        .await
        .equals("errors", json!({}));

    let wish = invitation.wishes().first().await?.expect("the wish was stored");
    let path = wish.media_path.clone().expect("the photo was stored");
    assert!(path.ends_with(".jpg"));
    let bytes = storage::get(&path).await?;
    assert!(!bytes.windows(4).any(|window| window == b"Exif"), "it keeps its EXIF");
    assert!(
        !bytes.windows(6).any(|window| window == b"15.500"),
        "it keeps where it was taken"
    );
    assert!(bytes.len() < sent.len());

    assert_upright(&bytes);
    assert_eq!(wish.media_bytes, Some(bytes.len() as u64));
    assert_eq!(invitation.storage_used().await?.photos, bytes.len() as u64);

    Ok(())
}

/// Turned a quarter clockwise and scaled to 2000 px: the dark left half of a 2400 by 1800 photo is now on top.
fn assert_upright(jpeg: &[u8]) {
    let upright = image::load_from_memory_with_format(jpeg, ImageFormat::Jpeg)
        .expect("the stored photo is a JPEG")
        .to_luma8();

    assert_eq!((upright.width(), upright.height()), (1500, 2000));
    assert!(upright.get_pixel(750, 100).0[0] < 100 && upright.get_pixel(750, 1900).0[0] > 150);
}

#[laravel::test]
async fn a_guests_webp_and_png_are_turned_upright_too(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;

    for (format, name) in [(ImageFormat::WebP, "photo.webp"), (ImageFormat::Png, "photo.png")] {
        let invitation = Invitation::factory().create().await?;
        send(
            &app,
            &invitation,
            Attachment::from_data(sideways(format, 2400, 1800), name),
        )
        .await
        .equals("errors", json!({}));

        let path = invitation
            .wishes()
            .first()
            .await?
            .and_then(|wish| wish.media_path)
            .expect("the photo was stored");
        assert!(path.ends_with(".jpg"));
        let bytes = storage::get(&path).await?;
        assert!(!bytes.windows(6).any(|window| window == b"15.500"));
        assert_upright(&bytes);
    }

    Ok(())
}

#[laravel::test]
async fn a_png_is_stored_and_served_as_a_jpeg(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    send(&app, &invitation, Attachment::from_data(png(300, 200), "photo.png"))
        .await
        .equals("errors", json!({}));
    let wish = invitation.wishes().first().await?.expect("the wish was stored");

    app.get(at(&invitation, &format!("/wishes/{}/media", wish.id)))
        .with_session(guest_session(&invitation, wish.id))
        .await
        .assert_ok()
        .assert_header("content-type", "image/jpeg");
    app.get(dashboard(&invitation, &format!("/wishes/{}/media", wish.id)))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_header("content-type", "image/jpeg");

    Ok(())
}

#[laravel::test]
async fn a_photo_that_doesnt_decode_is_refused(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;

    send(&app, &invitation, not_a_photo(4096))
        .await
        .equals("errors.media", "unreadable");
    assert_eq!(invitation.wishes().count().await?, 0);
    assert!(stored(&invitation).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_photo_refused_on_cheaper_grounds_is_never_decoded(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    // Refused for its size, its storage or the guest's uploads, not as unreadable, which only decoding finds.
    let invitation = Invitation::factory().create().await?;
    send(&app, &invitation, not_a_photo(10 * MEGABYTE + 1))
        .await
        .equals("errors.media", "too_large");

    let full = Invitation::factory().with_package("basic").create().await?;
    Wish::factory()
        .for_(Wish::invitation, &full)
        .with_media(
            MediaKind::Video,
            "invitations/1/wishes/earlier.mp4",
            500 * MEGABYTE as u64 - 2048,
        )
        .create()
        .await?;
    send(&app, &full, not_a_photo(4096))
        .await
        .equals("errors.media", "storage_full");

    let busy = Invitation::factory().create().await?;
    let uploads = format!("wish-media:{}:127.0.0.1", busy.id);
    for _ in 0..30 {
        rate_limit::hit(&uploads, Limit::per_hour(30)).await?;
    }
    send(&app, &busy, not_a_photo(4096))
        .await
        .equals("errors.wish", "throttled");

    for invitation in [&invitation, &full, &busy] {
        assert!(stored(invitation).await?.is_empty());
    }

    Ok(())
}

#[laravel::test]
async fn voice_notes_and_videos_are_still_stored_as_sent(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    let mut voice = b"ID3\x04\x00\x00\x00\x00\x00\x00".to_vec();
    voice.resize(5000, 3);

    app.post(at(&invitation, "/wishes"))
        .from(&at(&invitation, "/"))
        .form([("name", "Khalid"), ("message", "Mabrouk!"), ("media_kind", "audio")])
        .attach("media", Attachment::from_data(voice.clone(), "voice.mp3"))
        .await
        .assert_redirect_back_without_errors();

    let path = invitation
        .wishes()
        .first()
        .await?
        .and_then(|wish| wish.media_path)
        .expect("the voice note was stored");
    assert!(path.ends_with(".mp3"));
    assert_eq!(storage::get(&path).await?.to_vec(), voice);

    Ok(())
}

/// A flat PNG is tiny, while its JPEG is not.
fn flat_png() -> Vec<u8> {
    let mut bytes = Vec::new();
    RgbImage::from_pixel(2000, 2000, [200, 120, 90].into())
        .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
        .expect("a PNG is written");
    bytes
}

#[laravel::test]
async fn a_photo_whose_jpeg_outgrows_the_room_left_is_refused(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let sent = flat_png();
    let jpeg = Photo::prepare(&sent).expect("the PNG decodes").jpeg.len() as u64;
    assert!(jpeg > sent.len() as u64 + 1024, "the JPEG is the larger");

    // Room for the PNG as sent, but not for the JPEG it becomes.
    let invitation = Invitation::factory().with_package("basic").create().await?;
    Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_media(
            MediaKind::Video,
            "invitations/1/wishes/earlier.mp4",
            500 * MEGABYTE as u64 - sent.len() as u64 - 512,
        )
        .create()
        .await?;

    send(&app, &invitation, Attachment::from_data(sent, "flat.png"))
        .await
        .equals("errors.media", "storage_full");
    assert_eq!(invitation.wishes().count().await?, 1);
    assert!(stored(&invitation).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_voice_note_replaced_by_a_photo_is_deleted_and_the_jpeg_counted(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    let voice_note = "invitations/1/wishes/voice.mp3";
    storage::put(voice_note, b"ID3 a voice note".as_slice()).await?;
    let wish = Wish::factory()
        .for_(Wish::invitation, &invitation)
        .with_media(MediaKind::Audio, voice_note, 16)
        .create()
        .await?;

    let edit = |media: Attachment| {
        app.patch(at(&invitation, "/wishes/mine"))
            .from(&at(&invitation, "/"))
            .with_session(guest_session(&invitation, wish.id))
            .form([("name", "Khalid"), ("message", "Edited"), ("media_kind", "photo")])
            .attach("media", media)
            .follow_redirects()
    };

    edit(Attachment::from_data(png(300, 200), "photo.png"))
        .await
        .assert_inertia()
        .equals("errors", json!({}));
    let edited = Wish::find_or_fail(wish.id).await?;
    let photo = edited.media_path.clone().expect("the photo was stored");
    assert!(photo.ends_with(".jpg"));
    assert_eq!(edited.media_kind, Some(MediaKind::Photo));
    assert_eq!(edited.media_bytes, Some(storage::get(&photo).await?.len() as u64));
    disk.assert_missing(voice_note).await;

    // A photo that fails to decode leaves the one before it in place.
    edit(not_a_photo(4096))
        .await
        .assert_inertia()
        .equals("errors.media", "unreadable");
    let kept = Wish::find_or_fail(wish.id).await?;
    assert_eq!(kept.media_path.as_deref(), Some(photo.as_str()));
    assert_eq!(kept.media_bytes, edited.media_bytes);
    disk.assert_exists(&photo).await;
    assert_eq!(stored(&invitation).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_photo_with_more_pixels_than_are_decoded_is_refused_for_its_dimensions(
    app: Application,
) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    // A flat picture compresses to almost nothing, whatever it claims to measure.
    let mut huge = Vec::new();
    image::GrayImage::new(21_000, 400)
        .write_to(&mut Cursor::new(&mut huge), ImageFormat::Png)
        .expect("a PNG is written");

    send(&app, &invitation, Attachment::from_data(huge, "panorama.png"))
        .await
        .equals("errors.media", "too_many_pixels");
    assert_eq!(invitation.wishes().count().await?, 0);

    Ok(())
}

fn progressive_jpeg(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = jpeg_encoder::Encoder::new(&mut bytes, 80);
    encoder.set_progressive(true);
    encoder.set_sampling_factor(jpeg_encoder::SamplingFactor::R_4_4_4);
    let pixels = vec![150u8; (width * height * 3) as usize];
    encoder
        .encode(&pixels, width as u16, height as u16, jpeg_encoder::ColorType::Rgb)
        .expect("a progressive JPEG is written");
    bytes
}

#[laravel::test]
async fn a_progressive_jpeg_is_taken_up_to_the_pixels_its_decoding_has_room_for(
    app: Application,
) -> laravel::Result<()> {
    storage::fake("local")?;

    // Holding its coefficients as it decodes, a progressive JPEG has room for fewer pixels than a baseline one.
    let large = Invitation::factory().create().await?;
    send(
        &app,
        &large,
        Attachment::from_data(progressive_jpeg(6000, 5000), "IMG_0002.JPG"),
    )
    .await
    .equals("errors.media", "too_many_pixels");
    assert_eq!(large.wishes().count().await?, 0);

    let small = Invitation::factory().create().await?;
    send(
        &app,
        &small,
        Attachment::from_data(progressive_jpeg(600, 400), "IMG_0003.JPG"),
    )
    .await
    .equals("errors", json!({}));
    assert_eq!(small.wishes().count().await?, 1);

    Ok(())
}

#[test]
fn a_lossy_webp_has_room_for_more_pixels_than_a_lossless_one() {
    // 7000 by 5600: more than a lossless WebP is decoded at, as a lossy one needs less beside its picture.
    let photo = Photo::prepare(include_bytes!("fixtures/flat-lossy-39-megapixels.webp")).expect("the WebP is taken");

    let jpeg = image::load_from_memory_with_format(&photo.jpeg, ImageFormat::Jpeg).expect("it is stored as a JPEG");
    assert_eq!((jpeg.width(), jpeg.height()), (2000, 1600));
}
