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
/// Room for the decoded picture and what its decoder holds beside it (`working_bytes`); scaling and turning it need
/// less, since they work on the smaller copy.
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
        let format = reader.format();
        let mut decoder = reader.into_decoder()?;

        // `into_decoder` checks only the width and the height; the whole picture is reserved here.
        let (width, height) = decoder.dimensions();
        let pixels = u64::from(width) * u64::from(height);
        if pixels > MOST_PIXELS {
            return Err(PhotoError::TooLarge);
        }
        limits.reserve(decoder.total_bytes())?;
        limits.reserve(working_bytes(format, bytes, pixels))?;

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

/// What a decoder holds beside the picture it hands over, which `total_bytes` leaves out, as measured. A progressive
/// JPEG keeps every coefficient, two bytes a sample, until its last scan, and a little more for its blocks. A lossy
/// WebP decodes through a frame of its own, a byte and a half a pixel, and its transparency, coded losslessly, through
/// four bytes a pixel more; a lossless WebP through four bytes a pixel. A baseline JPEG and a PNG need little beside it.
fn working_bytes(format: Option<ImageFormat>, bytes: &[u8], pixels: u64) -> u64 {
    match format {
        Some(ImageFormat::Jpeg) => match kept_jpeg_samples(bytes) {
            (0, _) => 0,
            (samples, per_pixel) => pixels * (2 * samples + per_pixel) / per_pixel,
        },
        Some(ImageFormat::WebP) => pixels * webp_working_bytes_per_pixel(bytes),
        _ => 0,
    }
}

/// The samples whose coefficients a JPEG's decoder keeps for every `per_pixel` pixels: none for a baseline JPEG; for
/// a progressive one 3 for 1 when no component is subsampled, 6 for 4 at 4:2:0. A header this can't read counts as
/// the worst case, since the decoder may still read it.
fn kept_jpeg_samples(bytes: &[u8]) -> (u64, u64) {
    progressive_jpeg_samples(bytes).unwrap_or((3, 1))
}

fn progressive_jpeg_samples(bytes: &[u8]) -> Option<(u64, u64)> {
    let mut at = 2;
    while at + 4 <= bytes.len() {
        if bytes[at] != 0xFF {
            break;
        }
        let marker = bytes[at + 1];
        if marker == 0xFF || marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            at += if marker == 0xFF { 1 } else { 2 };
            continue;
        }
        let length = usize::from(u16::from_be_bytes([bytes[at + 2], bytes[at + 3]]));
        let segment = bytes.get(at + 4..at + 2 + length)?;
        match marker {
            0xC2 | 0xC6 | 0xCA | 0xCE => {
                let count = usize::from(*segment.get(5)?);
                let components = segment
                    .get(6..6 + 3 * count)?
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .map(|[_, sampling, _]| (u64::from(sampling >> 4).max(1), u64::from(sampling & 0x0F).max(1)));
                let (most_across, most_down) = components
                    .clone()
                    .fold((1, 1), |(across, down), (h, v)| (across.max(h), down.max(v)));
                let samples = components.map(|(h, v)| h * v).sum();
                return Some((samples, most_across * most_down));
            }
            0xC0 | 0xC1 | 0xC3 | 0xC5 | 0xC7 | 0xC9 | 0xCB | 0xCD => return Some((0, 1)),
            0xDA | 0xD9 => break,
            _ => at += 2 + length,
        }
    }
    None
}

/// Read from its chunks: `VP8L` is lossless, `ALPH` a lossy picture's transparency and `VP8 ` the lossy picture.
fn webp_working_bytes_per_pixel(bytes: &[u8]) -> u64 {
    let mut transparent = false;
    let mut at = 12;
    while let Some(header) = bytes.get(at..at + 8) {
        match &header[..4] {
            b"VP8L" => return 4,
            b"ALPH" => transparent = true,
            b"VP8 " => return if transparent { 7 } else { 2 },
            _ => {}
        }
        let length = u32::from_le_bytes([header[4], header[5], header[6], header[7]]) as usize;
        at += 8 + length + (length & 1);
    }
    7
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
