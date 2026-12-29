use std::io::Cursor;

use app::models::{Invitation, User};
use app::testing::{at, dashboard};
use image::codecs::jpeg::JpegEncoder;
use image::codecs::webp::WebPEncoder;
use image::{ImageEncoder, ImageFormat, RgbImage};
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;

/// A picture with a dark left half, so a turn shows in where the dark half ends up.
fn picture(width: u32, height: u32) -> RgbImage {
    RgbImage::from_fn(width, height, |x, _| {
        if x < width / 2 {
            [20, 20, 20].into()
        } else {
            [240, 240, 240].into()
        }
    })
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    picture(width, height)
        .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
        .expect("a PNG is written");
    bytes
}

/// A PNG whose header claims a size its few bytes never hold.
fn claims_to_be(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = png(2, 2);
    bytes[16..20].copy_from_slice(&width.to_be_bytes());
    bytes[20..24].copy_from_slice(&height.to_be_bytes());
    let crc = crc(&bytes[12..29]);
    bytes[29..33].copy_from_slice(&crc.to_be_bytes());
    bytes
}

fn crc(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for byte in data {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

fn webp(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    let image = picture(width, height);
    WebPEncoder::new_lossless(&mut bytes)
        .write_image(&image, width, height, image::ExtendedColorType::Rgb8)
        .expect("a WebP is written");
    bytes
}

/// A JPEG as a phone takes it: stored sideways, with an EXIF note to turn it and the phone's own description.
fn sideways_jpeg(width: u32, height: u32) -> Vec<u8> {
    let description = b"Taken at 15.5007N 32.5599E\0";
    let mut exif = Vec::new();
    exif.extend_from_slice(b"II\x2a\x00\x08\x00\x00\x00");
    exif.extend_from_slice(&2u16.to_le_bytes());
    // ImageDescription, ASCII, kept after the directory.
    exif.extend_from_slice(&0x010Eu16.to_le_bytes());
    exif.extend_from_slice(&2u16.to_le_bytes());
    exif.extend_from_slice(&(description.len() as u32).to_le_bytes());
    exif.extend_from_slice(&38u32.to_le_bytes());
    // Orientation 6: turn a quarter clockwise to see it upright.
    exif.extend_from_slice(&0x0112u16.to_le_bytes());
    exif.extend_from_slice(&3u16.to_le_bytes());
    exif.extend_from_slice(&1u32.to_le_bytes());
    exif.extend_from_slice(&6u16.to_le_bytes());
    exif.extend_from_slice(&[0, 0]);
    exif.extend_from_slice(&0u32.to_le_bytes());
    exif.extend_from_slice(description);

    let mut bytes = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut bytes, 90);
    encoder.set_exif_metadata(exif).expect("JPEG takes EXIF");
    encoder
        .write_image(&picture(width, height), width, height, image::ExtendedColorType::Rgb8)
        .expect("a JPEG is written");
    bytes
}

fn a_file_of(megabytes: usize, contents: Vec<u8>, name: &str) -> Attachment {
    let mut contents = contents;
    contents.resize(megabytes * 1024 * 1024, 0);

    Attachment::from_data(contents, name)
}

async fn stored(invitation: &Invitation) -> laravel::Result<image::DynamicImage> {
    let invitation = Invitation::find_or_fail(invitation.id).await?;
    let path = invitation.photo.expect("a photo is stored");
    let bytes = storage::get(&path).await?;

    Ok(image::load_from_memory_with_format(&bytes, ImageFormat::Jpeg).expect("the stored photo is a JPEG"))
}

#[laravel::test]
async fn the_owner_adds_a_photo_their_guests_see(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("photo", json!(null));
    app.get(at(&invitation, "/photo.jpg")).await.assert_not_found();

    app.post(dashboard(&invitation, "/photo"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/edit"))
        .attach("photo", Attachment::from_data(png(640, 480), "us.png"))
        .await
        .assert_redirect_back_without_errors();

    let saved = Invitation::find_or_fail(invitation.id).await?;
    let path = saved.photo.clone().expect("the photo is stored");
    assert!(path.starts_with(&format!("invitations/{}/photo-", invitation.id)) && path.ends_with(".jpg"));
    disk.assert_exists(&path).await;
    let version = saved.photo_version().expect("the photo has a version");

    app.get(at(&invitation, "/"))
        .await
        .assert_inertia()
        .equals("photo", format!("/photo.jpg?v={version}"));
    app.get(at(&invitation, "/photo.jpg"))
        .await
        .assert_ok()
        .assert_header("content-type", "image/jpeg")
        .assert_header("x-content-type-options", "nosniff");
    app.get(dashboard(&invitation, "/edit"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals(
            "photo",
            format!("/dashboard/invitations/{}/photo?v={version}", invitation.slug),
        );
    app.get(dashboard(&invitation, "/preview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals(
            "photo",
            format!("/dashboard/invitations/{}/photo?v={version}", invitation.slug),
        );
    app.get(dashboard(&invitation, "/photo"))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_header("content-type", "image/jpeg");

    Ok(())
}

#[laravel::test]
async fn jpeg_png_and_webp_photos_are_taken(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    for (name, bytes) in [
        ("us.jpg", sideways_jpeg(64, 32)),
        ("us.png", png(64, 32)),
        ("us.webp", webp(64, 32)),
    ] {
        app.post(dashboard(&invitation, "/photo"))
            .acting_as(&owner)
            .attach("photo", Attachment::from_data(bytes, name))
            .await
            .assert_redirect();

        assert!(
            Invitation::find_or_fail(invitation.id).await?.photo.is_some(),
            "{name} was not taken"
        );
    }

    Ok(())
}

#[laravel::test]
async fn a_stored_photo_is_upright_small_enough_and_tells_nothing_about_where_it_was_taken(
    app: Application,
) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    app.post(dashboard(&invitation, "/photo"))
        .acting_as(&owner)
        .attach("photo", Attachment::from_data(sideways_jpeg(80, 40), "us.jpg"))
        .await
        .assert_redirect();

    let path = Invitation::find_or_fail(invitation.id)
        .await?
        .photo
        .expect("the photo is stored");
    let bytes = storage::get(&path).await?;
    assert!(
        !bytes.windows(4).any(|window| window == b"Exif"),
        "the stored photo keeps its EXIF"
    );
    assert!(
        !bytes.windows(6).any(|window| window == b"15.500"),
        "the stored photo keeps where it was taken"
    );

    // Turned a quarter clockwise, the dark left half is now on top.
    let upright = stored(&invitation).await?.to_luma8();
    assert_eq!((upright.width(), upright.height()), (40, 80));
    assert!(upright.get_pixel(20, 10).0[0] < 100 && upright.get_pixel(20, 70).0[0] > 150);

    app.post(dashboard(&invitation, "/photo"))
        .acting_as(&owner)
        .attach("photo", Attachment::from_data(png(3000, 1500), "big.png"))
        .await
        .assert_redirect();

    let scaled = stored(&invitation).await?;
    assert_eq!((scaled.width(), scaled.height()), (2000, 1000));

    // JPEG has no transparency: a clear PNG turns white, not black.
    let mut clear = Vec::new();
    image::RgbaImage::from_pixel(8, 8, [0, 0, 0, 0].into())
        .write_to(&mut Cursor::new(&mut clear), ImageFormat::Png)
        .expect("a PNG is written");
    app.post(dashboard(&invitation, "/photo"))
        .acting_as(&owner)
        .attach("photo", Attachment::from_data(clear, "clear.png"))
        .await
        .assert_redirect();
    assert!(stored(&invitation).await?.to_luma8().get_pixel(4, 4).0[0] > 240);

    Ok(())
}

#[laravel::test]
async fn only_a_jpeg_png_or_webp_photo_up_to_10_mb_is_taken(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let gif = b"GIF89a\x01\x00\x01\x00\x80\x00\x00\x00\x00\x00\xff\xff\xff!\xf9\x04\x01\x00\x00\x00\x00,\x00\x00\x00\x00\x01\x00\x01\x00\x00\x02\x02D\x01\x00;".to_vec();
    let mut truncated = png(64, 32);
    truncated.truncate(60);

    for attachment in [
        Attachment::from_data(gif, "us.gif"),
        Attachment::from_data("<svg xmlns='http://www.w3.org/2000/svg'/>", "us.png"),
        Attachment::from_data("not a photo", "us.jpg"),
        a_file_of(12, sideways_jpeg(16, 16), "huge.jpg"),
    ] {
        app.post(dashboard(&invitation, "/photo"))
            .acting_as(&owner)
            .attach("photo", attachment)
            .await
            .assert_invalid(&["photo"]);
    }

    // A few bytes that claim to be a 9000 × 9000 picture, within the width limit but more pixels than any camera
    // takes, and hundreds of megabytes to decode.
    app.post(dashboard(&invitation, "/photo"))
        .acting_as(&owner)
        .header("Accept", "application/json")
        .attach("photo", Attachment::from_data(claims_to_be(9_000, 9_000), "bomb.png"))
        .await
        .assert_status(422)
        .assert_json_path("errors.photo", json!(["too_many_pixels"]));

    // Looks like a PNG, but doesn't decode.
    app.post(dashboard(&invitation, "/photo"))
        .acting_as(&owner)
        .attach("photo", Attachment::from_data(truncated, "us.png"))
        .await
        .assert_invalid(&["photo"]);

    assert!(Invitation::find_or_fail(invitation.id).await?.photo.is_none());
    disk.assert_missing(&format!("invitations/{}", invitation.id)).await;

    Ok(())
}

#[laravel::test]
async fn a_replaced_or_removed_photo_is_deleted(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;

    app.post(dashboard(&invitation, "/photo"))
        .acting_as(&owner)
        .attach("photo", Attachment::from_data(png(64, 32), "first.png"))
        .await
        .assert_redirect();
    let first = Invitation::find_or_fail(invitation.id)
        .await?
        .photo
        .expect("the first photo is stored");

    app.post(dashboard(&invitation, "/photo"))
        .acting_as(&owner)
        .attach("photo", Attachment::from_data(webp(32, 64), "second.webp"))
        .await
        .assert_redirect();
    let second = Invitation::find_or_fail(invitation.id)
        .await?
        .photo
        .expect("the second photo is stored");

    assert_ne!(first, second);
    disk.assert_missing(&first).await;
    disk.assert_exists(&second).await;

    app.delete(dashboard(&invitation, "/photo"))
        .acting_as(&owner)
        .from(&dashboard(&invitation, "/edit"))
        .await
        .assert_redirect_back_without_errors();

    assert!(Invitation::find_or_fail(invitation.id).await?.photo.is_none());
    disk.assert_missing(&second).await;
    app.get(at(&invitation, "/photo.jpg")).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_photo_is_served_only_from_its_own_invitation(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;
    let owner = User::find_or_fail(invitation.user_id).await?;
    let neighbour = Invitation::factory().create().await?;
    let stranger = User::find_or_fail(neighbour.user_id).await?;

    app.post(dashboard(&invitation, "/photo"))
        .acting_as(&owner)
        .attach("photo", Attachment::from_data(png(64, 32), "us.png"))
        .await
        .assert_redirect();

    app.get(at(&invitation, "/photo.jpg")).await.assert_ok();
    app.get(at(&neighbour, "/photo.jpg")).await.assert_not_found();
    app.get(dashboard(&invitation, "/photo"))
        .acting_as(&stranger)
        .await
        .assert_forbidden();
    app.post(dashboard(&invitation, "/photo"))
        .acting_as(&stranger)
        .attach("photo", Attachment::from_data(png(64, 32), "theirs.png"))
        .await
        .assert_forbidden();
    app.delete(dashboard(&invitation, "/photo"))
        .acting_as(&stranger)
        .await
        .assert_forbidden();

    assert!(Invitation::find_or_fail(invitation.id).await?.photo.is_some());

    Ok(())
}
