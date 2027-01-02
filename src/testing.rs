use std::sync::{Arc, Mutex};

use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::MakesHttpRequests;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Metadata, Subscriber};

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
            // Nor does a developer's own checkout or Paddle account: no test holds a real key, and checkout is asking
            // unless a test sets made-up values.
            ("CHECKOUT", "requests"),
            ("PADDLE_ENVIRONMENT", ""),
            ("PADDLE_API_KEY", ""),
            ("PADDLE_CLIENT_TOKEN", ""),
            ("PADDLE_WEBHOOK_SECRET", ""),
            // Nor a developer's own Cloudflare account: tests that send through it set made-up ones.
            ("CLOUDFLARE_EMAIL_ACCOUNT_ID", ""),
            ("CLOUDFLARE_EMAIL_API_TOKEN", ""),
            // A developer's own contact never reaches a test; tests that need one set a made-up one...
            ("SUPPORT_EMAIL", ""),
            ("SUPPORT_WHATSAPP", ""),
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

/// Gives guests what waits in the invitation's draft, as its owner's update does.
pub async fn update_for_guests(app: &Application, invitation: &crate::models::Invitation) -> laravel::Result<()> {
    let owner = crate::models::User::find_or_fail(invitation.user_id).await?;
    app.post(dashboard(invitation, "/update"))
        .acting_as(&owner)
        .from(&dashboard(invitation, "/edit"))
        .await
        .assert_redirect_back_without_errors();

    Ok(())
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

/// A minimal MP4, M4A or MOV, as a phone's recorder writes one: a `ftyp`, the `moov` describing its tracks and the
/// `mdat` holding their samples, with the variants the media checks must tell apart.
#[derive(Clone, Default)]
pub struct Mp4 {
    brand: Option<[u8; 4]>,
    video_frames: Option<u32>,
    moov_last: bool,
    largesize: bool,
    size_zero_last: bool,
    fragmented: bool,
    truncated: bool,
}

impl Mp4 {
    /// A voice note as Safari records one: an `isom` MP4 with one sound track.
    pub fn voice_note() -> Self {
        Self {
            brand: Some(*b"isom"),
            ..Self::default()
        }
    }

    /// An M4A, as an iPhone's Voice Memos saves one.
    pub fn m4a() -> Self {
        Self {
            brand: Some(*b"M4A "),
            ..Self::default()
        }
    }

    /// A QuickTime file as an iPhone's camera writes one, with a `ftyp` of brand `qt  `.
    pub fn quicktime() -> Self {
        Self {
            brand: Some(*b"qt  "),
            ..Self::default()
        }
    }

    /// A QuickTime file that starts with `wide` and `mdat` rather than a `ftyp`, as older cameras write one.
    pub fn quicktime_without_ftyp() -> Self {
        Self::default()
    }

    /// With a video track of `frames` samples beside the sound; one is how an M4A's cover art may be stored.
    pub fn with_video(self, frames: u32) -> Self {
        Self {
            video_frames: Some(frames),
            ..self
        }
    }

    /// The `moov` after the `mdat`, as phones write it once the recording ends.
    pub fn moov_last(self) -> Self {
        Self {
            moov_last: true,
            ..self
        }
    }

    /// The `mdat`'s size in the 64-bit `largesize`.
    pub fn largesize(self) -> Self {
        Self {
            largesize: true,
            ..self
        }
    }

    /// The last box, the `mdat`, with a size of 0: it runs to the end of the file.
    pub fn size_zero_last(self) -> Self {
        Self {
            size_zero_last: true,
            ..self
        }
    }

    /// Samples in `moof` fragments, with `mvex` in the `moov`, as a live recording writes them.
    pub fn fragmented(self) -> Self {
        Self {
            fragmented: true,
            ..self
        }
    }

    /// Cut short, as an upload that broke off.
    pub fn truncated(self) -> Self {
        Self {
            truncated: true,
            ..self
        }
    }

    pub fn bytes(&self) -> Vec<u8> {
        let samples = |frames: u32| if self.fragmented { 0 } else { frames };
        let mut movie = iso_box(b"mvhd", &[0; 100]);
        movie.extend(track(1, b"soun", samples(50)));
        if let Some(frames) = self.video_frames {
            movie.extend(track(2, b"vide", samples(frames)));
        }
        if self.fragmented {
            movie.extend(iso_box(b"mvex", &iso_box(b"trex", &[0; 24])));
        }
        let moov = iso_box(b"moov", &movie);

        let mdat = if self.largesize {
            let contents = [7u8; 600];
            let mut mdat = 1u32.to_be_bytes().to_vec();
            mdat.extend_from_slice(b"mdat");
            mdat.extend_from_slice(&(16 + contents.len() as u64).to_be_bytes());
            mdat.extend_from_slice(&contents);
            mdat
        } else {
            iso_box(b"mdat", &[7; 600])
        };

        let mut file = match self.brand {
            Some(brand) => iso_box(b"ftyp", &[&brand[..], &[0, 0, 2, 0], &brand[..], b"mp41"].concat()),
            None => iso_box(b"wide", &[]),
        };
        let mut rest = if self.moov_last || self.brand.is_none() {
            vec![mdat, moov]
        } else {
            vec![moov, mdat]
        };
        if self.fragmented {
            let mut fragment = iso_box(b"mfhd", &[0; 8]);
            fragment.extend(traf(1, 50));
            if let Some(frames) = self.video_frames {
                fragment.extend(traf(2, frames));
            }
            rest.push(iso_box(b"moof", &fragment));
            rest.push(iso_box(b"mdat", &[7; 300]));
        }
        if self.size_zero_last {
            let last = rest.last_mut().expect("there are boxes");
            last[..4].copy_from_slice(&0u32.to_be_bytes());
        }
        file.extend(rest.concat());
        if self.truncated {
            file.truncate(file.len() - 200);
        }
        file
    }
}

fn iso_box(kind: &[u8; 4], contents: &[u8]) -> Vec<u8> {
    let mut bytes = (8 + contents.len() as u32).to_be_bytes().to_vec();
    bytes.extend_from_slice(kind);
    bytes.extend_from_slice(contents);
    bytes
}

fn track(id: u32, handler: &[u8; 4], samples: u32) -> Vec<u8> {
    let mut header = vec![0; 12];
    header.extend_from_slice(&id.to_be_bytes());
    header.resize(84, 0);

    let mut hdlr = vec![0; 8];
    hdlr.extend_from_slice(handler);
    hdlr.resize(25, 0);
    let mut stsz = vec![0; 8];
    stsz.extend_from_slice(&samples.to_be_bytes());
    stsz.extend((0..samples).flat_map(|_| 12u32.to_be_bytes()));
    let table = iso_box(b"stbl", &iso_box(b"stsz", &stsz));
    let media = [iso_box(b"hdlr", &hdlr), iso_box(b"minf", &table)].concat();

    iso_box(b"trak", &[iso_box(b"tkhd", &header), iso_box(b"mdia", &media)].concat())
}

fn traf(id: u32, samples: u32) -> Vec<u8> {
    let tfhd = [&[0u8; 4][..], &id.to_be_bytes()].concat();
    let trun = [&[0u8; 4][..], &samples.to_be_bytes()].concat();

    iso_box(b"traf", &[iso_box(b"tfhd", &tfhd), iso_box(b"trun", &trun)].concat())
}

/// A minimal WebM as Chrome and Firefox record one: an EBML header, then a Segment of unknown size holding its tracks
/// and a cluster.
#[derive(Clone)]
pub struct WebM {
    doc_type: &'static str,
    video: bool,
    segment: bool,
}

impl WebM {
    pub fn voice_note() -> Self {
        Self {
            doc_type: "webm",
            video: false,
            segment: true,
        }
    }

    pub fn with_video(self) -> Self {
        Self { video: true, ..self }
    }

    pub fn doc_type(self, doc_type: &'static str) -> Self {
        Self { doc_type, ..self }
    }

    pub fn without_segment(self) -> Self {
        Self { segment: false, ..self }
    }

    pub fn bytes(&self) -> Vec<u8> {
        let header = [ebml(&[0x42, 0x86], &[1]), ebml(&[0x42, 0x82], self.doc_type.as_bytes())].concat();
        let mut file = ebml(&[0x1A, 0x45, 0xDF, 0xA3], &header);
        if !self.segment {
            return file;
        }

        let entry = |number: u8, kind: u8, codec: &str| {
            let fields = [
                ebml(&[0xD7], &[number]),
                ebml(&[0x83], &[kind]),
                ebml(&[0x86], codec.as_bytes()),
            ];
            ebml(&[0xAE], &fields.concat())
        };
        let mut tracks = entry(1, 2, "A_OPUS");
        if self.video {
            tracks.extend(entry(2, 1, "V_VP8"));
        }
        let info = ebml(
            &[0x15, 0x49, 0xA9, 0x66],
            &ebml(&[0x2A, 0xD7, 0xB1], &[0x0F, 0x42, 0x40]),
        );
        let cluster = ebml(
            &[0x1F, 0x43, 0xB6, 0x75],
            &[ebml(&[0xE7], &[0]), ebml(&[0xA3], &[0x81; 40])].concat(),
        );

        // A recording's segment has an unknown size: all ones.
        file.extend_from_slice(&[0x18, 0x53, 0x80, 0x67, 0x01, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
        file.extend([info, ebml(&[0x16, 0x54, 0xAE, 0x6B], &tracks), cluster].concat());
        file
    }
}

/// An EBML element with its size in eight bytes.
fn ebml(id: &[u8], contents: &[u8]) -> Vec<u8> {
    let mut bytes = id.to_vec();
    bytes.push(0x01);
    bytes.extend_from_slice(&(contents.len() as u64).to_be_bytes()[1..]);
    bytes.extend_from_slice(contents);
    bytes
}

/// An Ogg file of one stream whose first packet is `first_packet`, such as `OpusHead…` or `\x80theora…`, then a
/// page of sound.
pub fn ogg(first_packet: &[u8]) -> Vec<u8> {
    ogg_streams(&[first_packet])
}

/// An Ogg file of several streams: each one's first page, in order, then a page of the last.
pub fn ogg_streams(first_packets: &[&[u8]]) -> Vec<u8> {
    let mut file: Vec<u8> = first_packets
        .iter()
        .flat_map(|packet| ogg_page(0x02, 0, packet))
        .collect();
    file.extend(ogg_page(0x00, 1, &[9; 120]));
    file
}

pub fn ogg_opus() -> Vec<u8> {
    ogg(b"OpusHead\x01\x01\x38\x01\x80\xBB\x00\x00\x00\x00\x00")
}

fn ogg_page(flags: u8, sequence: u32, packet: &[u8]) -> Vec<u8> {
    let mut page = b"OggS\x00".to_vec();
    page.push(flags);
    page.extend_from_slice(&[0; 8]);
    page.extend_from_slice(&1u32.to_le_bytes());
    page.extend_from_slice(&sequence.to_le_bytes());
    page.extend_from_slice(&[0; 4]);
    page.push(1);
    page.push(packet.len() as u8);
    page.extend_from_slice(packet);
    page
}

/// An ID3v2 tag of `padding` bytes, all zeros, as a tagged MP3 starts.
pub fn id3(padding: u32) -> Vec<u8> {
    let syncsafe = [21, 14, 7, 0].map(|shift| ((padding >> shift) & 0x7F) as u8);
    let mut tag = b"ID3\x04\x00\x00".to_vec();
    tag.extend_from_slice(&syncsafe);
    tag.resize(10 + padding as usize, 0);
    tag
}

/// `count` MPEG-1 layer III frames at 128 kbit/s and 44.1 kHz, 417 bytes each.
pub fn mp3_frames(count: usize) -> Vec<u8> {
    let mut frame = vec![0xFF, 0xFB, 0x90, 0x64];
    frame.resize(417, 0x55);
    frame.repeat(count)
}

/// An MP3 after an ID3v2 tag of `padding` bytes, with frames where the tag ends or, without, bytes that are none.
pub fn mp3(padding: u32, frames: bool) -> Vec<u8> {
    let mut file = id3(padding);
    if frames {
        file.extend(mp3_frames(3));
    } else {
        file.resize(file.len() + 1200, 0x55);
    }
    file
}

/// The events logged on this thread while it is set, as their messages. `tracing::subscriber::set_default` makes it
/// this thread's subscriber only, which is enough: a `#[laravel::test]` runs on a current-thread runtime, and the
/// request is handled on its task.
#[derive(Clone, Default)]
pub struct Logged(Arc<Mutex<Vec<(tracing::Level, String)>>>);

impl Logged {
    pub fn lines(&self) -> Vec<String> {
        self.at_or_above(tracing::Level::TRACE)
    }

    /// Only the messages logged as errors.
    pub fn errors(&self) -> Vec<String> {
        self.at_or_above(tracing::Level::ERROR)
    }

    fn at_or_above(&self, level: tracing::Level) -> Vec<String> {
        self.0
            .lock()
            .expect("the log is readable")
            .iter()
            .filter(|(logged, _)| *logged <= level)
            .map(|(_, message)| message.clone())
            .collect()
    }
}

struct Message<'a>(&'a mut String);

impl Visit for Message<'_> {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        if field.name() == "message" {
            self.0.push_str(&format!("{value:?}"));
        }
    }
}

impl Subscriber for Logged {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let mut message = String::new();
        event.record(&mut Message(&mut message));
        self.0
            .lock()
            .expect("the log is writable")
            .push((*event.metadata().level(), message));
    }

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}
