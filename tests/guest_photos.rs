use std::io::Cursor;

use app::models::{Invitation, MediaKind, User, Wish};
use app::testing::{at, dashboard, guest_session, sideways_jpeg};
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
    let sent = sideways_jpeg(4000, 3000);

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

    // Turned a quarter clockwise and scaled to 2000 px: the dark left half is now on top.
    let upright = image::load_from_memory_with_format(&bytes, ImageFormat::Jpeg)
        .expect("the stored photo is a JPEG")
        .to_luma8();
    assert_eq!((upright.width(), upright.height()), (1500, 2000));
    assert!(upright.get_pixel(750, 100).0[0] < 100 && upright.get_pixel(750, 1900).0[0] > 150);

    assert_eq!(wish.media_bytes, Some(bytes.len() as u64));
    assert_eq!(invitation.storage_used().await?.photos, bytes.len() as u64);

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
