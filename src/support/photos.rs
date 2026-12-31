use std::io::Cursor;
use std::time::Duration;

use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ImageDecoder, ImageError, ImageFormat, ImageReader, Limits, Rgb, RgbImage};
use laravel::http::UploadedFile;
use sha2::{Digest, Sha256};
use tokio::sync::SemaphorePermit;

use crate::config::services::Photos;

/// The longest side a stored photo keeps: sharp on any screen, light on a phone's data.
pub const LONGEST_SIDE: u32 = 2000;

const JPEG_QUALITY: u8 = 85;

/// More than a 48-megapixel camera takes and as much as a phone's panorama. A file a few kilobytes long can claim any
/// size, so the size is checked before anything is decoded.
const MOST_PIXELS: u64 = 64_000_000;
const MOST_PIXELS_ACROSS: u32 = 20_000;
/// Room for the decoded picture itself; scaling and turning it need less, since they work on the smaller copy.
const MOST_DECODING_BYTES: u64 = 256 * 1024 * 1024;

/// Photos are decoded one at a time, so a few uploads at once can't take the server's memory between them.
static DECODING: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(1);

/// The one turn to decode a photo; held until its decoding is done.
pub type Turn = SemaphorePermit<'static>;

/// A photo made safe to serve: decoded, turned upright, scaled down and encoded again as JPEG, so nothing of the
/// file as sent survives, its metadata and location included.
pub struct Photo {
    pub jpeg: Vec<u8>,
    /// Changes with the picture, so the link to it does too.
    pub version: String,
}

#[derive(Debug, thiserror::Error)]
pub enum PhotoError {
    #[error("the file is not a photo that can be read: {0}")]
    Unreadable(image::ImageError),
    #[error("the photo could not be read: {0}")]
    Io(#[from] std::io::Error),
    #[error("the photo has more pixels than a photo is decoded with")]
    TooLarge,
}

impl From<ImageError> for PhotoError {
    fn from(error: ImageError) -> Self {
        match error {
            ImageError::Limits(_) => Self::TooLarge,
            error => Self::Unreadable(error),
        }
    }
}

impl Photo {
    /// The one turn to decode, or none once the photo has waited as long as it may. Taken before the upload is read,
    /// so photos waiting for one hold nothing in memory but their temporary file.
    pub async fn take_turn() -> laravel::Result<Option<Turn>> {
        let wait = Duration::from_secs(laravel::config().section::<Photos>().decoding_wait_seconds);

        match tokio::time::timeout(wait, DECODING.acquire()).await {
            Ok(turn) => Ok(Some(turn.map_err(laravel::Error::from)?)),
            Err(_) => Ok(None),
        }
    }

    pub async fn from_upload(turn: Turn, upload: &UploadedFile) -> laravel::Result<Result<Self, PhotoError>> {
        let bytes = upload.bytes().await?;

        Self::decode(turn, bytes).await
    }

    /// Decoding a large photo takes a while, so it is done off the request's thread. The turn goes with it: a guest
    /// who leaves stops waiting for the decode, not the decode itself, which keeps its memory until it is done.
    pub async fn decode(turn: Turn, bytes: Vec<u8>) -> laravel::Result<Result<Self, PhotoError>> {
        tokio::task::spawn_blocking(move || {
            let _turn = turn;
            Self::prepare(&bytes)
        })
        .await
        .map_err(laravel::Error::from)
    }

    pub fn prepare(bytes: &[u8]) -> Result<Self, PhotoError> {
        let mut limits = Limits::default();
        limits.max_image_width = Some(MOST_PIXELS_ACROSS);
        limits.max_image_height = Some(MOST_PIXELS_ACROSS);
        limits.max_alloc = Some(MOST_DECODING_BYTES);

        let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
        reader.limits(limits.clone());
        let webp = reader.format() == Some(ImageFormat::WebP);
        let mut decoder = reader.into_decoder()?;

        // `into_decoder` checks only the width and the height; the whole picture is reserved here.
        let (width, height) = decoder.dimensions();
        let pixels = u64::from(width) * u64::from(height);
        if pixels > MOST_PIXELS {
            return Err(PhotoError::TooLarge);
        }
        limits.reserve(decoder.total_bytes())?;
        // A WebP decodes through a picture of its own, four bytes a pixel, before the one it hands over.
        if webp {
            limits.reserve(pixels * 4)?;
        }

        let orientation = decoder.orientation()?;
        let mut image = DynamicImage::from_decoder(decoder)?;

        // Scaled before it is turned, so the turn copies the small picture rather than the large one. `thumbnail`
        // averages in integers, where `resize` would hold a floating-point copy larger than the photo itself.
        if image.width().max(image.height()) > LONGEST_SIDE {
            image = image.thumbnail(LONGEST_SIDE, LONGEST_SIDE);
        }
        image.apply_orientation(orientation);

        let mut jpeg = Vec::new();
        JpegEncoder::new_with_quality(&mut jpeg, JPEG_QUALITY).encode_image(&on_white(&image))?;
        let version = hex::encode(&Sha256::digest(&jpeg)[..8]);

        Ok(Self { jpeg, version })
    }
}

/// JPEG has no transparency, so a PNG's clear parts become white rather than black.
fn on_white(image: &DynamicImage) -> RgbImage {
    let rgba = image.to_rgba8();

    RgbImage::from_fn(rgba.width(), rgba.height(), |x, y| {
        let [red, green, blue, alpha] = rgba.get_pixel(x, y).0;
        let over = |channel: u8| ((u16::from(channel) * u16::from(alpha) + 255 * (255 - u16::from(alpha))) / 255) as u8;

        Rgb([over(red), over(green), over(blue)])
    })
}
