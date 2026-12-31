use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    on_database("sqlite://storage/app/testing.sqlite?mode=rwc").refresh_database()
}

/// An application for tests on a database of their own, such as one built as an older version of the app left it.
pub fn on_database(url: &str) -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("APP_URL", "http://localhost:8000"),
            ("CACHE_STORE", "memory"),
            ("DB_CONNECTION", "sqlite"),
            ("FEATURE_STORE", "memory"),
            // Tests that don't fake the disk still draw share cards and delete invitations' folders; never in the
            // developer's own.
            ("FILESYSTEM_LOCAL_ROOT", "storage/app/testing"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("REGISTRATION_OPEN", "true"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .with_env("DATABASE_URL", url)
}

/// The address of a page of an invitation, at its own subdomain.
pub fn at(invitation: &crate::models::Invitation, path: &str) -> String {
    format!("http://{}.localhost:8000{path}", invitation.slug)
}

/// The address of a page of an invitation in its owner's dashboard.
pub fn dashboard(invitation: &crate::models::Invitation, path: &str) -> String {
    format!("/dashboard/invitations/{}{path}", invitation.slug)
}

/// A guest's session that remembers sending `wish_id` to the invitation.
pub fn guest_session(invitation: &crate::models::Invitation, wish_id: u64) -> serde_json::Value {
    serde_json::json!({ crate::http::handlers::wishes::own_wish_key(invitation): wish_id })
}

/// A guest's session that remembers giving the invitation the answer `rsvp_id`.
pub fn rsvp_session(invitation: &crate::models::Invitation, rsvp_id: u64) -> serde_json::Value {
    serde_json::json!({ crate::http::handlers::rsvps::own_rsvp_key(invitation): rsvp_id })
}

/// A photo as a phone takes it: stored sideways, with an EXIF note to turn it and the phone's own description of
/// where it was taken. Its left half is dark, so a turn shows in where the dark half ends up.
pub fn sideways(format: image::ImageFormat, width: u32, height: u32) -> Vec<u8> {
    use image::codecs::{jpeg::JpegEncoder, png::PngEncoder, webp::WebPEncoder};
    use image::{ExtendedColorType, ImageEncoder, ImageFormat};

    fn write(mut encoder: impl ImageEncoder, width: u32, height: u32) {
        encoder
            .set_exif_metadata(sideways_exif())
            .expect("the format takes EXIF");
        encoder
            .write_image(&half_dark(width, height), width, height, ExtendedColorType::Rgb8)
            .expect("the photo is written");
    }

    let mut bytes = Vec::new();
    match format {
        ImageFormat::Jpeg => write(JpegEncoder::new_with_quality(&mut bytes, 90), width, height),
        ImageFormat::Png => write(PngEncoder::new(&mut bytes), width, height),
        ImageFormat::WebP => write(WebPEncoder::new_lossless(&mut bytes), width, height),
        format => panic!("no sideways {format:?}"),
    }
    bytes
}

pub fn sideways_jpeg(width: u32, height: u32) -> Vec<u8> {
    sideways(image::ImageFormat::Jpeg, width, height)
}

/// Orientation 6, turn a quarter clockwise to see it upright, and a description naming where it was taken.
fn sideways_exif() -> Vec<u8> {
    let description = b"Taken at 15.5007N 32.5599E\0";
    let mut exif = Vec::new();
    exif.extend_from_slice(b"II\x2a\x00\x08\x00\x00\x00");
    exif.extend_from_slice(&2u16.to_le_bytes());
    // ImageDescription, ASCII, kept after the directory.
    exif.extend_from_slice(&0x010Eu16.to_le_bytes());
    exif.extend_from_slice(&2u16.to_le_bytes());
    exif.extend_from_slice(&(description.len() as u32).to_le_bytes());
    exif.extend_from_slice(&38u32.to_le_bytes());
    exif.extend_from_slice(&0x0112u16.to_le_bytes());
    exif.extend_from_slice(&3u16.to_le_bytes());
    exif.extend_from_slice(&1u32.to_le_bytes());
    exif.extend_from_slice(&6u16.to_le_bytes());
    exif.extend_from_slice(&[0, 0]);
    exif.extend_from_slice(&0u32.to_le_bytes());
    exif.extend_from_slice(description);
    exif
}

fn half_dark(width: u32, height: u32) -> image::RgbImage {
    image::RgbImage::from_fn(width, height, |x, _| {
        if x < width / 2 {
            [20, 20, 20].into()
        } else {
            [240, 240, 240].into()
        }
    })
}
