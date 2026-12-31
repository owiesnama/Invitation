use std::io::Cursor;
use std::sync::{Arc, Mutex};

use app::models::{Invitation, MediaKind};
use app::support::media::{self, Problem, Verdict};
use app::testing::{Mp4, WebM, at, mp3, ogg, ogg_opus};
use laravel::http::client::Attachment;
use laravel::rate_limit::{self, Limit};
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::json;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Metadata, Subscriber};

fn verdict(bytes: Vec<u8>, content_type: &str, kind: MediaKind) -> Verdict {
    media::check(&mut Cursor::new(bytes), content_type, kind).expect("the bytes are read")
}

fn malformed(verdict: Verdict) -> bool {
    matches!(verdict, Verdict::Fails(Problem::Malformed(_)))
}

#[test]
fn valid_mp4_m4a_and_mov_files_pass_in_every_layout_phones_write() {
    for mp4 in [
        Mp4::voice_note(),
        Mp4::voice_note().moov_last(),
        Mp4::voice_note().largesize(),
        Mp4::voice_note().size_zero_last(),
        Mp4::voice_note().fragmented(),
        Mp4::voice_note().fragmented().size_zero_last(),
    ] {
        assert_eq!(verdict(mp4.bytes(), "video/mp4", MediaKind::Audio), Verdict::Passes);
        assert_eq!(verdict(mp4.bytes(), "video/mp4", MediaKind::Video), Verdict::Passes);
    }
    assert_eq!(
        verdict(Mp4::m4a().bytes(), "audio/m4a", MediaKind::Audio),
        Verdict::Passes
    );
    assert_eq!(
        verdict(
            Mp4::quicktime_without_ftyp().with_video(30).bytes(),
            "video/quicktime",
            MediaKind::Video
        ),
        Verdict::Passes
    );
}

#[test]
fn a_truncated_or_broken_mp4_fails() {
    assert!(malformed(verdict(
        Mp4::voice_note().truncated().bytes(),
        "video/mp4",
        MediaKind::Audio
    )));
    assert!(malformed(verdict(
        Mp4::voice_note().moov_last().truncated().bytes(),
        "video/mp4",
        MediaKind::Video
    )));

    // An MP4 must start with `ftyp`, which only a QuickTime file may go without.
    let without_ftyp = Mp4::quicktime_without_ftyp().bytes();
    assert!(malformed(verdict(without_ftyp, "video/mp4", MediaKind::Video)));

    let mut without_moov = Mp4::voice_note().bytes();
    let moov = without_moov
        .windows(4)
        .position(|window| window == b"moov")
        .expect("there is a moov");
    without_moov[moov..moov + 4].copy_from_slice(b"free");
    assert_eq!(
        verdict(without_moov, "video/mp4", MediaKind::Video),
        Verdict::Fails(Problem::Malformed("it has no `moov` box".into()))
    );
}

#[test]
fn a_video_sent_as_a_voice_note_fails_but_cover_art_passes() {
    for mp4 in [
        Mp4::voice_note().with_video(30),
        Mp4::voice_note().with_video(30).moov_last(),
        Mp4::voice_note().with_video(30).fragmented(),
    ] {
        assert_eq!(
            verdict(mp4.bytes(), "video/mp4", MediaKind::Audio),
            Verdict::Fails(Problem::VideoAsVoiceNote)
        );
        assert_eq!(verdict(mp4.bytes(), "video/mp4", MediaKind::Video), Verdict::Passes);
    }
    assert_eq!(
        verdict(Mp4::m4a().with_video(1).bytes(), "audio/m4a", MediaKind::Audio),
        Verdict::Passes
    );
    assert_eq!(
        verdict(WebM::voice_note().with_video().bytes(), "video/webm", MediaKind::Audio),
        Verdict::Fails(Problem::VideoAsVoiceNote)
    );
    assert_eq!(
        verdict(ogg(b"\x80theora\x03\x02\x01"), "audio/ogg", MediaKind::Audio),
        Verdict::Fails(Problem::VideoAsVoiceNote)
    );
}

#[test]
fn webm_files_need_their_doc_type_and_a_segment() {
    assert_eq!(
        verdict(WebM::voice_note().bytes(), "video/webm", MediaKind::Audio),
        Verdict::Passes
    );
    assert_eq!(
        verdict(WebM::voice_note().with_video().bytes(), "video/webm", MediaKind::Video),
        Verdict::Passes
    );
    assert_eq!(
        verdict(
            WebM::voice_note().doc_type("matroska").bytes(),
            "video/webm",
            MediaKind::Audio
        ),
        Verdict::Passes
    );

    assert!(malformed(verdict(
        WebM::voice_note().doc_type("avi").bytes(),
        "video/webm",
        MediaKind::Audio
    )));
    assert!(malformed(verdict(
        WebM::voice_note().without_segment().bytes(),
        "video/webm",
        MediaKind::Video
    )));
}

#[test]
fn ogg_files_name_their_codec_in_their_first_packet() {
    assert_eq!(verdict(ogg_opus(), "audio/opus", MediaKind::Audio), Verdict::Passes);
    assert_eq!(
        verdict(ogg(b"\x01vorbis\x00\x00\x00\x00"), "audio/ogg", MediaKind::Audio),
        Verdict::Passes
    );
    assert_eq!(
        verdict(ogg(b"\x7FFLAC\x01\x00"), "audio/ogg", MediaKind::Audio),
        Verdict::Passes
    );
    assert_eq!(
        verdict(ogg(b"Speex   1.2"), "audio/ogg", MediaKind::Audio),
        Verdict::Passes
    );

    assert!(malformed(verdict(ogg(b"\x01unknown"), "audio/ogg", MediaKind::Audio)));
    let mut not_first = ogg_opus();
    not_first[5] = 0;
    assert!(malformed(verdict(not_first, "audio/opus", MediaKind::Audio)));
}

#[test]
fn an_mp3_has_a_frame_where_its_id3_tag_ends() {
    assert_eq!(verdict(mp3(0, true), "audio/mpeg", MediaKind::Audio), Verdict::Passes);
    assert_eq!(verdict(mp3(300, true), "audio/mpeg", MediaKind::Audio), Verdict::Passes);
    assert!(malformed(verdict(mp3(300, false), "audio/mpeg", MediaKind::Audio)));
}

#[test]
fn types_without_a_check_pass() {
    for content_type in ["audio/aac", "audio/amr", "audio/x-flac", "audio/x-aiff", "audio/x-wav"] {
        assert_eq!(verdict(vec![0; 64], content_type, MediaKind::Audio), Verdict::Passes);
    }
}

#[test]
fn a_large_recording_is_walked_by_its_boxes_not_read_whole() {
    // More than a check reads, in an `mdat` it skips by its size.
    let mut mp4 = Mp4::voice_note().with_video(30).size_zero_last().bytes();
    mp4.resize(mp4.len() + 40 * 1024 * 1024, 0);

    assert_eq!(verdict(mp4, "video/mp4", MediaKind::Video), Verdict::Passes);
}

#[test]
fn a_file_whose_tracks_lie_past_what_is_read_is_unsure() {
    let segment = |webm: &[u8]| {
        webm.windows(4)
            .position(|window| window == [0x18, 0x53, 0x80, 0x67])
            .expect("a segment")
    };

    // Tracks larger than a check reads.
    let mut webm = WebM::voice_note().bytes();
    webm.truncate(segment(&webm) + 12);
    webm.extend_from_slice(&[0x16, 0x54, 0xAE, 0x6B, 0x01, 0x00, 0x00, 0x00, 0x00, 0x50, 0x00, 0x00]);
    webm.resize(webm.len() + 5 * 1024 * 1024, 0);
    assert!(matches!(
        verdict(webm, "video/webm", MediaKind::Audio),
        Verdict::Unsure(_)
    ));

    // A cluster before any tracks.
    let mut webm = WebM::voice_note().bytes();
    webm.truncate(segment(&webm) + 12);
    webm.extend_from_slice(&[0x1F, 0x43, 0xB6, 0x75, 0x81, 0x00]);
    assert!(matches!(
        verdict(webm, "video/webm", MediaKind::Audio),
        Verdict::Unsure(_)
    ));
}

/// The events logged on this thread while it is set, as their messages.
#[derive(Clone, Default)]
struct Logged(Arc<Mutex<Vec<String>>>);

impl Logged {
    fn lines(&self) -> Vec<String> {
        self.0.lock().expect("the log is readable").clone()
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
        self.0.lock().expect("the log is writable").push(message);
    }

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}

async fn send(
    app: &Application,
    invitation: &Invitation,
    kind: &str,
    file: Attachment,
) -> laravel::inertia::AssertablePage {
    app.post(at(invitation, "/wishes"))
        .from(&at(invitation, "/"))
        .form([("name", "Khalid"), ("message", "Mabrouk!"), ("media_kind", kind)])
        .attach("media", file)
        .follow_redirects()
        .await
        .assert_inertia()
}

#[laravel::test]
async fn a_file_the_checks_would_refuse_is_logged_and_still_stored(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let logged = Logged::default();
    let _logging = tracing::subscriber::set_default(logged.clone());
    let invitation = Invitation::factory().create().await?;

    send(
        &app,
        &invitation,
        "audio",
        Attachment::from_data(Mp4::voice_note().with_video(30).bytes(), "note.mp4"),
    )
    .await
    .equals("errors", json!({}));
    send(
        &app,
        &invitation,
        "video",
        Attachment::from_data(Mp4::voice_note().truncated().bytes(), "clip.mp4"),
    )
    .await
    .equals("errors", json!({}));

    assert_eq!(invitation.wishes().count().await?, 2);
    let refusals: Vec<String> = logged
        .lines()
        .into_iter()
        .filter(|line| line.starts_with("Media check would refuse"))
        .collect();
    assert_eq!(refusals.len(), 2, "{refusals:?}");
    assert!(refusals[0].contains(&format!(
        "a voice note (video/mp4, {} bytes) on invitation {}: it has a video track",
        Mp4::voice_note().with_video(30).bytes().len(),
        invitation.id
    )));
    assert!(refusals[1].contains("a video (video/mp4,") && refusals[1].contains("runs past the end of the file"));

    Ok(())
}

#[laravel::test]
async fn valid_recordings_are_stored_without_a_line_logged(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let logged = Logged::default();
    let _logging = tracing::subscriber::set_default(logged.clone());
    let invitation = Invitation::factory().create().await?;

    for (kind, file) in [
        (
            "audio",
            Attachment::from_data(Mp4::voice_note().fragmented().bytes(), "note.mp4"),
        ),
        ("audio", Attachment::from_data(WebM::voice_note().bytes(), "note.webm")),
        ("audio", Attachment::from_data(ogg_opus(), "note.ogg")),
        ("audio", Attachment::from_data(mp3(64, true), "note.mp3")),
        (
            "video",
            Attachment::from_data(Mp4::voice_note().with_video(30).moov_last().bytes(), "clip.mp4"),
        ),
        (
            "video",
            Attachment::from_data(WebM::voice_note().with_video().bytes(), "clip.webm"),
        ),
    ] {
        send(&app, &invitation, kind, file).await.equals("errors", json!({}));
    }

    assert_eq!(invitation.wishes().count().await?, 6);
    let checks: Vec<String> = logged
        .lines()
        .into_iter()
        .filter(|line| line.starts_with("Media check"))
        .collect();
    assert!(checks.is_empty(), "{checks:?}");

    Ok(())
}

#[laravel::test]
async fn an_upload_refused_on_cheaper_grounds_is_never_checked(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let logged = Logged::default();
    let _logging = tracing::subscriber::set_default(logged.clone());
    let invitation = Invitation::factory().create().await?;
    let uploads = format!("wish-media:{}:127.0.0.1", invitation.id);
    for _ in 0..30 {
        rate_limit::hit(&uploads, Limit::per_hour(30)).await?;
    }

    send(
        &app,
        &invitation,
        "video",
        Attachment::from_data(Mp4::voice_note().truncated().bytes(), "clip.mp4"),
    )
    .await
    .equals("errors.wish", "throttled");
    assert!(!logged.lines().iter().any(|line| line.starts_with("Media check")));

    Ok(())
}

#[laravel::test]
async fn a_png_renamed_mp4_is_refused_by_its_type(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let invitation = Invitation::factory().create().await?;

    let mut png = Vec::new();
    image::RgbImage::new(16, 16)
        .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
        .expect("a PNG is written");

    send(&app, &invitation, "video", Attachment::from_data(png, "clip.mp4"))
        .await
        .equals("errors.media", "unsupported");
    assert_eq!(invitation.wishes().count().await?, 0);

    Ok(())
}
