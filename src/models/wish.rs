use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Invitation;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum WishStatus {
    Pending,
    Approved,
    Rejected,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MediaKind {
    Photo,
    Audio,
    Video,
}

impl MediaKind {
    /// Whether a file whose contents identify as `content_type` may be attached as this kind.
    pub fn accepts(self, content_type: &str) -> bool {
        match self {
            Self::Photo => matches!(content_type, "image/jpeg" | "image/png" | "image/webp"),
            // A recorded voice note is an MP4 or WebM file with no picture, which identifies as video...
            Self::Audio => content_type.starts_with("audio/") || matches!(content_type, "video/mp4" | "video/webm"),
            Self::Video => matches!(content_type, "video/mp4" | "video/webm" | "video/quicktime"),
        }
    }

    pub fn max_megabytes(self) -> u64 {
        match self {
            Self::Photo | Self::Audio => 10,
            Self::Video => 50,
        }
    }
}

#[model]
pub struct Wish {
    pub id: u64,
    #[serde(skip)]
    pub invitation_id: u64,
    pub name: String,
    pub message: String,
    pub status: WishStatus,
    pub media_kind: Option<MediaKind>,
    #[serde(skip)]
    pub media_path: Option<String>,
    /// The attachment's stored size; empty for one stored before sizes were kept, until `storage:measure` reads it.
    #[serde(skip)]
    pub media_bytes: Option<u64>,
    #[default]
    pub media_status: WishStatus,
    /// The guest's own choice: a private message or attachment is only ever seen by the couple.
    pub message_is_public: bool,
    pub media_is_public: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub invitation: BelongsTo<Invitation>,
}

impl Wish {
    /// A message is shown to everyone once its guest made it public and the couple approved it.
    pub fn has_public_message(&self) -> bool {
        self.message_is_public && self.status == WishStatus::Approved
    }

    /// An attachment is shown to everyone once its guest made it public and the couple approved it.
    pub fn has_public_media(&self) -> bool {
        self.media_path.is_some() && self.media_is_public && self.media_status == WishStatus::Approved
    }
}

#[factory(Wish)]
pub struct WishFactory;

impl WishFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Wish> {
        create!(Wish {
            invitation: Invitation::factory(),
            name: fake.name(),
            message: fake.sentence(),
            status: WishStatus::Pending,
            media_kind: None,
            media_path: None,
            message_is_public: true,
            media_is_public: true,
        })
    }

    pub fn approved(self) -> Self {
        self.state(|wish, _| wish.status(WishStatus::Approved))
    }

    pub fn with_photo(self, path: &'static str) -> Self {
        self.state(move |wish, _| {
            wish.media_kind(Some(MediaKind::Photo))
                .media_path(Some(path.to_string()))
        })
    }

    /// With an attachment of `kind` at `path`, measured as `bytes`.
    pub fn with_media(self, kind: MediaKind, path: &'static str, bytes: u64) -> Self {
        self.state(move |wish, _| {
            wish.media_kind(Some(kind))
                .media_path(Some(path.to_string()))
                .media_bytes(Some(bytes))
        })
    }

    pub fn with_private_message(self) -> Self {
        self.state(|wish, _| wish.message_is_public(false))
    }

    pub fn with_private_media(self) -> Self {
        self.state(|wish, _| wish.media_is_public(false))
    }

    pub fn with_approved_media(self) -> Self {
        self.state(|wish, _| wish.media_status(WishStatus::Approved))
    }
}
