use std::io::Cursor;

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageReader, Limits, Rgb, RgbImage};
use sha2::{Digest, Sha256};

/// The longest side a stored photo keeps: sharp on any screen, light on a phone's data.
pub const LONGEST_SIDE: u32 = 2000;

const JPEG_QUALITY: u8 = 85;

/// Wider or taller than this is no photo a phone takes, and would need too much memory to decode.
const MOST_PIXELS_ACROSS: u32 = 12_000;
const MOST_DECODING_BYTES: u64 = 384 * 1024 * 1024;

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
    Unreadable(#[from] image::ImageError),
    #[error("the photo could not be read: {0}")]
    Io(#[from] std::io::Error),
}

impl Photo {
    /// Decoding a large photo takes a while, so it is done off the request's thread.
    pub async fn from_upload(bytes: Vec<u8>) -> laravel::Result<Result<Self, PhotoError>> {
        tokio::task::spawn_blocking(move || Self::prepare(&bytes))
            .await
            .map_err(laravel::Error::from)
    }

    pub fn prepare(bytes: &[u8]) -> Result<Self, PhotoError> {
        let mut limits = Limits::default();
        limits.max_image_width = Some(MOST_PIXELS_ACROSS);
        limits.max_image_height = Some(MOST_PIXELS_ACROSS);
        limits.max_alloc = Some(MOST_DECODING_BYTES);

        let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
        reader.limits(limits);
        let mut decoder = reader.into_decoder()?;
        let orientation = decoder.orientation()?;
        let mut image = DynamicImage::from_decoder(decoder)?;
        image.apply_orientation(orientation);

        if image.width().max(image.height()) > LONGEST_SIDE {
            image = image.resize(LONGEST_SIDE, LONGEST_SIDE, FilterType::Lanczos3);
        }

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
