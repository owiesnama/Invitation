//! Checks that a voice note or video is the container its first bytes claim, and that a voice note holds no video.
//! Only the containers are read, never the sound or pictures, and only their headers: a box or element is skipped by
//! its stated size, so a 50 MB video costs a few kilobytes of reads. Every size is the file's word, so arithmetic on
//! one is checked.

use std::fmt;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::sync::atomic::{AtomicBool, Ordering};

use laravel::http::UploadedFile;

use crate::models::MediaKind;

/// The most a check reads of one file. A file whose answer lies further in is accepted as unsure.
const BUDGET: u64 = 4 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Passes,
    Fails(Problem),
    /// The answer lies beyond what a check reads, or in a part it doesn't read.
    Unsure(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    Malformed(String),
    VideoAsVoiceNote,
}

impl fmt::Display for Problem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Malformed(reason) => formatter.write_str(reason),
            Self::VideoAsVoiceNote => formatter.write_str("it has a video track with frames, sent as a voice note"),
        }
    }
}

fn malformed(reason: impl Into<String>) -> Result<Verdict, Stop> {
    Ok(Verdict::Fails(Problem::Malformed(reason.into())))
}

fn unsure(reason: impl Into<String>) -> Result<Verdict, Stop> {
    Ok(Verdict::Unsure(reason.into()))
}

/// The containers checked; any other accepted type passes unchecked. Only the types `MediaKind::accepts` lets
/// through are named.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Container {
    Mp4,
    QuickTime,
    WebM,
    Ogg,
    Mp3,
}

impl Container {
    fn of(content_type: &str) -> Option<Self> {
        match content_type {
            "video/mp4" | "audio/m4a" => Some(Self::Mp4),
            "video/quicktime" => Some(Self::QuickTime),
            "video/webm" => Some(Self::WebM),
            "audio/ogg" | "audio/opus" => Some(Self::Ogg),
            "audio/mpeg" => Some(Self::Mp3),
            _ => None,
        }
    }
}

static FAILING: AtomicBool = AtomicBool::new(false);

/// Makes every check fail as a file that can't be read would, so a test can see an upload survive one.
#[doc(hidden)]
pub fn fail_every_check(failing: bool) {
    FAILING.store(failing, Ordering::SeqCst);
}

/// The upload's verdict, read from its temporary file off the request's thread.
pub async fn check_upload(upload: &UploadedFile, kind: MediaKind) -> laravel::Result<Verdict> {
    let Some(content_type) = upload.content_type().map(str::to_owned) else {
        return Ok(Verdict::Passes);
    };
    let upload = upload.clone();

    let verdict = tokio::task::spawn_blocking(move || {
        if FAILING.load(Ordering::SeqCst) {
            return Err(io::Error::other("checks are made to fail"));
        }
        let mut file = File::open(upload.path())?;
        check(&mut file, &content_type, kind)
    })
    .await
    .map_err(laravel::Error::from)?;

    Ok(verdict?)
}

/// The verdict on a file whose contents identify as `content_type`, attached as `kind`.
pub fn check(file: &mut (impl Read + Seek), content_type: &str, kind: MediaKind) -> io::Result<Verdict> {
    let Some(container) = Container::of(content_type) else {
        return Ok(Verdict::Passes);
    };
    let length = file.seek(SeekFrom::End(0))?;
    let mut reader = Reader {
        file,
        length,
        budget: BUDGET,
    };
    let voice_note = kind == MediaKind::Audio;

    let verdict = match container {
        Container::Mp4 | Container::QuickTime => iso_media(&mut reader, container, voice_note),
        Container::WebM => webm(&mut reader, voice_note),
        Container::Ogg => ogg(&mut reader, voice_note),
        Container::Mp3 => mp3(&mut reader),
    };

    match verdict {
        Ok(verdict) => Ok(verdict),
        Err(Stop::Budget) => Ok(Verdict::Unsure(
            "its structure runs past the bytes a check reads".into(),
        )),
        Err(Stop::Io(error)) => Err(error),
    }
}

enum Stop {
    Io(io::Error),
    Budget,
}

impl From<io::Error> for Stop {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

struct Reader<'a, R> {
    file: &'a mut R,
    length: u64,
    budget: u64,
}

impl<R: Read + Seek> Reader<'_, R> {
    /// Up to `count` bytes at `at`, fewer at the end of the file; never more than the budget left, so `count` fits
    /// in memory.
    fn read(&mut self, at: u64, count: u64) -> Result<Vec<u8>, Stop> {
        let count = count.min(self.length.saturating_sub(at));
        if count > self.budget {
            return Err(Stop::Budget);
        }
        self.budget -= count;

        let mut bytes = vec![0; count as usize];
        self.file.seek(SeekFrom::Start(at))?;
        self.file.read_exact(&mut bytes)?;
        Ok(bytes)
    }
}

fn escaped(bytes: &[u8]) -> String {
    bytes.escape_ascii().to_string()
}

/// A box of an ISO media file (MP4, M4A, MOV): its type, where its contents start and where it ends.
struct IsoBox {
    kind: [u8; 4],
    contents: u64,
    end: u64,
}

const MOV_FIRST_BOXES: [&[u8; 4]; 6] = [b"ftyp", b"wide", b"free", b"skip", b"mdat", b"moov"];

fn iso_media(reader: &mut Reader<impl Read + Seek>, container: Container, voice_note: bool) -> Result<Verdict, Stop> {
    let mut boxes = Vec::new();
    let mut at = 0;
    // A few bytes past the last box, as some writers leave (a newline), are no box at all; zeros past it read as a
    // box of size 0, which runs to the end.
    while reader.length - at >= 8 {
        let header = reader.read(at, 16)?;
        let found = match iso_box(&header, at, reader.length) {
            Ok(found) => found,
            Err(problem) => return malformed(format!("the box at byte {at} {problem}")),
        };
        if found.end > reader.length {
            let kind = escaped(&found.kind);
            return malformed(format!("the `{kind}` box at byte {at} runs past the end of the file"));
        }
        at = found.end;
        boxes.push(found);
    }

    let Some(first) = boxes.first() else {
        return malformed("it holds no boxes");
    };
    match container {
        Container::QuickTime if !MOV_FIRST_BOXES.contains(&&first.kind) => {
            let kind = escaped(&first.kind);
            return malformed(format!("a QuickTime file doesn't start with a `{kind}` box"));
        }
        Container::Mp4 if &first.kind != b"ftyp" => return malformed("it doesn't start with `ftyp`"),
        _ => {}
    }
    let Some(moov) = boxes.iter().find(|found| &found.kind == b"moov") else {
        return malformed("it has no `moov` box");
    };

    if !voice_note {
        return Ok(Verdict::Passes);
    }
    let movie = reader.read(moov.contents, moov.end - moov.contents)?;
    let fragmented = children(&movie).any(|(kind, _)| &kind == b"mvex");

    for (kind, track) in children(&movie) {
        if &kind != b"trak" {
            continue;
        }
        let Some(media) = child(track, b"mdia") else { continue };
        let handler = child(media, b"hdlr").and_then(|hdlr| hdlr.get(8..12));
        if handler != Some(b"vide") {
            continue;
        }
        let samples = [b"minf", b"stbl"]
            .iter()
            .try_fold(media, |inner, kind| child(inner, kind))
            .and_then(|table| child(table, b"stsz").or_else(|| child(table, b"stz2")))
            .and_then(|sizes| sizes.get(8..12))
            .map_or(0, be_u32);
        if samples > 1 {
            return Ok(Verdict::Fails(Problem::VideoAsVoiceNote));
        }
        if fragmented {
            let id = child(track, b"tkhd").and_then(track_id);
            return fragmented_samples(reader, &boxes, id);
        }
    }

    Ok(Verdict::Passes)
}

/// A fragmented file keeps its samples in `moof` boxes, each `traf` naming its track in `tfhd`.
fn fragmented_samples(
    reader: &mut Reader<impl Read + Seek>,
    boxes: &[IsoBox],
    id: Option<u32>,
) -> Result<Verdict, Stop> {
    let mut samples = 0u64;
    for fragment in boxes.iter().filter(|found| &found.kind == b"moof") {
        let fragment = reader.read(fragment.contents, fragment.end - fragment.contents)?;
        for (kind, track) in children(&fragment) {
            let names_the_track = child(track, b"tfhd").and_then(|tfhd| tfhd.get(4..8)).map(be_u32) == id;
            if &kind != b"traf" || !names_the_track {
                continue;
            }
            for (kind, run) in children(track) {
                if &kind == b"trun" {
                    samples = samples.saturating_add(u64::from(run.get(4..8).map_or(0, be_u32)));
                }
            }
        }
        if samples > 1 {
            return Ok(Verdict::Fails(Problem::VideoAsVoiceNote));
        }
    }

    Ok(Verdict::Passes)
}

fn track_id(header: &[u8]) -> Option<u32> {
    // Version 1 has 64-bit times before the id.
    let at = if header.first() == Some(&1) { 20 } else { 12 };
    header.get(at..at + 4).map(be_u32)
}

fn be_u32(bytes: &[u8]) -> u32 {
    u32::from_be_bytes(bytes.try_into().expect("four bytes"))
}

/// The box whose header is at `at` of a file or box of `length` bytes, read from `header`, its first 16 bytes; a
/// size of 0 runs to the end.
fn iso_box(header: &[u8], at: u64, length: u64) -> Result<IsoBox, &'static str> {
    const INCOMPLETE: &str = "has no complete header";

    let size = u64::from(be_u32(header.get(0..4).ok_or(INCOMPLETE)?));
    let kind = header.get(4..8).ok_or(INCOMPLETE)?.try_into().map_err(|_| INCOMPLETE)?;
    let (size, header_length) = match size {
        0 => (length.saturating_sub(at), 8),
        1 => {
            let largesize = header.get(8..16).ok_or(INCOMPLETE)?;
            (u64::from_be_bytes(largesize.try_into().map_err(|_| INCOMPLETE)?), 16)
        }
        size => (size, 8),
    };
    if size < header_length {
        return Err("states a size smaller than its header");
    }
    let end = at
        .checked_add(size)
        .ok_or("states a 64-bit size larger than any file")?;

    Ok(IsoBox {
        kind,
        contents: at + header_length,
        end,
    })
}

/// The boxes inside a box already read, by type and contents; one that doesn't fit ends the list.
fn children(contents: &[u8]) -> impl Iterator<Item = ([u8; 4], &[u8])> {
    let mut at = 0usize;
    std::iter::from_fn(move || {
        let rest = contents.get(at..)?;
        let found = iso_box(rest, 0, rest.len() as u64).ok()?;
        let start = at.checked_add(usize::try_from(found.contents).ok()?)?;
        let end = at.checked_add(usize::try_from(found.end).ok()?)?;
        let inner = contents.get(start..end)?;
        at = end;
        Some((found.kind, inner))
    })
}

fn child<'a>(contents: &'a [u8], kind: &[u8; 4]) -> Option<&'a [u8]> {
    children(contents)
        .find(|(found, _)| found == kind)
        .map(|(_, inner)| inner)
}

const EBML: u64 = 0x1A45_DFA3;
const DOC_TYPE: u64 = 0x4282;
const SEGMENT: u64 = 0x1853_8067;
const TRACKS: u64 = 0x1654_AE6B;
const TRACK_ENTRY: u64 = 0xAE;
const TRACK_TYPE: u64 = 0x83;
const CLUSTER: u64 = 0x1F43_B675;
const VIDEO_TRACK: u8 = 1;

/// An element's id, the length of its contents (none when unknown, as a recording's live segment is) and how many
/// bytes its header takes.
struct Element {
    id: u64,
    size: Option<u64>,
    header: u64,
}

/// A variable-length integer: its value, with the length marker kept for ids, and its length in bytes.
fn vint(bytes: &[u8], keep_marker: bool) -> Option<(u64, usize)> {
    let first = *bytes.first()?;
    let length = first.leading_zeros() as usize + 1;
    if length > 8 {
        return None;
    }
    let mut value = u64::from(if keep_marker {
        first
    } else {
        first & 0xFFu8.checked_shr(length as u32).unwrap_or(0)
    });
    for byte in bytes.get(1..length)? {
        value = (value << 8) | u64::from(*byte);
    }
    Some((value, length))
}

fn element(bytes: &[u8]) -> Option<Element> {
    let (id, id_length) = vint(bytes, true)?;
    let (size, size_length) = vint(bytes.get(id_length..)?, false)?;
    let unknown = size == (1 << (7 * size_length)) - 1;

    Some(Element {
        id,
        size: (!unknown).then_some(size),
        header: (id_length + size_length) as u64,
    })
}

/// The elements inside one already read, by id and contents.
fn elements(contents: &[u8]) -> impl Iterator<Item = (u64, &[u8])> {
    let mut at = 0usize;
    std::iter::from_fn(move || {
        let found = element(contents.get(at..)?)?;
        let start = at.checked_add(usize::try_from(found.header).ok()?)?;
        let end = start.checked_add(usize::try_from(found.size?).ok()?)?;
        let inner = contents.get(start..end)?;
        at = end;
        Some((found.id, inner))
    })
}

fn webm(reader: &mut Reader<impl Read + Seek>, voice_note: bool) -> Result<Verdict, Stop> {
    let start = reader.read(0, 12)?;
    let Some(header) = element(&start).filter(|header| header.id == EBML) else {
        return malformed("it doesn't start with an EBML header");
    };
    let Some(size) = header.size else {
        return malformed("its EBML header has no size");
    };
    let contents = reader.read(header.header, size)?;
    if contents.len() as u64 != size {
        return malformed("its EBML header runs past the end of the file");
    }
    let doc_type = elements(&contents)
        .find(|(id, _)| *id == DOC_TYPE)
        .map(|(_, value)| value);
    match doc_type {
        Some(b"webm" | b"matroska") => {}
        Some(other) => return malformed(format!("its DocType is `{}`, not `webm`", escaped(other))),
        None => return malformed("its EBML header has no DocType"),
    }

    // The header was read whole above, so its size is within the file and this can't overflow.
    let segment_at = header.header + size;
    let Some(segment) = element(&reader.read(segment_at, 12)?).filter(|segment| segment.id == SEGMENT) else {
        return malformed("no Segment follows its EBML header");
    };
    if !voice_note {
        return Ok(Verdict::Passes);
    }

    // The tracks come before the first cluster; a segment of unknown size, as a recording's, runs to the end.
    let mut at = segment_at + segment.header;
    let end = segment
        .size
        .and_then(|size| at.checked_add(size))
        .map_or(reader.length, |end| end.min(reader.length));
    while at < end {
        let Some(found) = element(&reader.read(at, 12)?) else {
            return malformed(format!("the element at byte {at} has no complete header"));
        };
        let contents_at = at + found.header;
        match (found.id, found.size) {
            (TRACKS, Some(size)) => {
                let tracks = reader.read(contents_at, size)?;
                let video = elements(&tracks)
                    .filter(|(id, _)| *id == TRACK_ENTRY)
                    .any(|(_, entry)| elements(entry).any(|(id, value)| id == TRACK_TYPE && value == [VIDEO_TRACK]));
                return Ok(if video {
                    Verdict::Fails(Problem::VideoAsVoiceNote)
                } else {
                    Verdict::Passes
                });
            }
            (CLUSTER, _) | (_, None) => break,
            (_, Some(size)) => match contents_at.checked_add(size) {
                Some(next) => at = next,
                None => return malformed(format!("the element at byte {at} states a size larger than any file")),
            },
        }
    }

    unsure("its tracks weren't found before its first cluster")
}

const BEGINNING_OF_STREAM: u8 = 0x02;

/// The first packets an Ogg stream of sound may begin with: Opus, Vorbis, FLAC (and its first mapping), Speex.
const SOUND_CODECS: [&[u8]; 5] = [b"OpusHead", b"\x01vorbis", b"\x7FFLAC", b"fLaC", b"Speex   "];
const THEORA: &[u8] = b"\x80theora";
/// Skeleton describes the other streams and holds none of its own.
const SKELETON: &[u8] = b"fishead\0";

fn ogg(reader: &mut Reader<impl Read + Seek>, voice_note: bool) -> Result<Verdict, Stop> {
    let mut at = 0u64;
    let mut first_packets = Vec::new();

    // A file of several streams starts with each one's first page, so every first packet names its codec.
    loop {
        let header = reader.read(at, 27)?;
        if header.len() < 27 || &header[..4] != b"OggS" || header[5] & BEGINNING_OF_STREAM == 0 {
            break;
        }
        let segments = u64::from(header[26]);
        let lacing = reader.read(at + 27, segments)?;
        let body = lacing.iter().map(|&length| u64::from(length)).sum::<u64>();
        first_packets.push(reader.read(at + 27 + segments, body.min(8))?);
        at += 27 + segments + body;
    }

    if first_packets.is_empty() {
        return malformed("its first page isn't the beginning of a stream");
    }
    for packet in first_packets.iter().filter(|packet| !packet.starts_with(SKELETON)) {
        if packet.starts_with(THEORA) {
            if voice_note {
                return Ok(Verdict::Fails(Problem::VideoAsVoiceNote));
            }
        } else if !SOUND_CODECS.iter().any(|codec| packet.starts_with(codec)) {
            return unsure(format!("a stream's codec, `{}`, isn't one it knows", escaped(packet)));
        }
    }

    Ok(Verdict::Passes)
}

/// How far past its tags an MP3's first frame is looked for.
const MP3_WINDOW: u64 = 64 * 1024;
const MOST_ID3_TAGS: usize = 8;

fn mp3(reader: &mut Reader<impl Read + Seek>) -> Result<Verdict, Stop> {
    // Tags may be stacked, one after another, before the first frame.
    let mut at = 0u64;
    for _ in 0..MOST_ID3_TAGS {
        let header = reader.read(at, 10)?;
        if header.len() < 10 || !header.starts_with(b"ID3") {
            break;
        }
        let size = header[6..10]
            .iter()
            .fold(0u64, |size, byte| (size << 7) | u64::from(byte & 0x7F));
        let footer = if header[5] & 0x10 != 0 { 10 } else { 0 };
        at += 10 + size + footer;
    }

    // A tag may understate its size or be followed by padding, so the first frame is looked for, and taken only
    // when another frame's header starts where it ends.
    let window = reader.read(at, MP3_WINDOW + 4)?;
    for (offset, candidate) in window.windows(4).enumerate() {
        let Some(length) = frame_length(candidate) else {
            continue;
        };
        let next_offset = offset + length as usize;
        let next = match window.get(next_offset..next_offset + 4) {
            Some(next) => next.to_vec(),
            None => reader.read(at + next_offset as u64, 4)?,
        };
        if frame_length(&next).is_some() {
            return Ok(Verdict::Passes);
        }
    }

    unsure(format!(
        "no MPEG frame begins within {} KB after byte {at}",
        MP3_WINDOW / 1024
    ))
}

/// The length of the MPEG audio frame whose header starts `header`, or none if it isn't one.
fn frame_length(header: &[u8]) -> Option<u64> {
    const MPEG1: [[u64; 14]; 3] = [
        [32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448],
        [32, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 384],
        [32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320],
    ];
    const MPEG2: [[u64; 14]; 2] = [
        [32, 48, 56, 64, 80, 96, 112, 128, 144, 160, 176, 192, 224, 256],
        [8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160],
    ];
    const RATES: [[u64; 3]; 3] = [[11025, 12000, 8000], [22050, 24000, 16000], [44100, 48000, 32000]];

    let &[0xFF, second, third, _] = header else {
        return None;
    };
    // Version bits: 3 is MPEG-1, 2 MPEG-2, 0 MPEG-2.5. Layer bits: 3 is layer I, 2 layer II, 1 layer III.
    let version = (second >> 3) & 0b11;
    let layer = (second >> 1) & 0b11;
    let bitrate_index = usize::from(third >> 4);
    let rate_index = usize::from((third >> 2) & 0b11);
    let padding = u64::from((third >> 1) & 1);
    if second & 0xE0 != 0xE0
        || version == 1
        || layer == 0
        || bitrate_index == 0
        || bitrate_index == 15
        || rate_index == 3
    {
        return None;
    }

    let mpeg1 = version == 3;
    let kilobits = if mpeg1 {
        MPEG1[usize::from(3 - layer)][bitrate_index - 1]
    } else {
        MPEG2[usize::from(layer != 3)][bitrate_index - 1]
    };
    let bitrate = kilobits * 1000;
    let rate = RATES[usize::from(version.saturating_sub(1))][rate_index];

    Some(match layer {
        3 => (12 * bitrate / rate + padding) * 4,
        1 if !mpeg1 => 72 * bitrate / rate + padding,
        _ => 144 * bitrate / rate + padding,
    })
}
