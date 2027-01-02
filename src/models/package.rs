use laravel::db;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::MediaKind;
use crate::support::money::{self, Unit};
use crate::support::themes;

/// What a package lets an invitation use. `None` is no limit, and a field missing from an older package or
/// purchase reads as no limit too: one sold before a limit existed can't have promised less.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, db::Json)]
#[serde(default)]
pub struct Limits {
    /// The themes it allows, or every theme.
    pub themes: Option<Vec<String>>,
    /// Whether the couple may choose a theme's palette and font.
    pub looks: bool,
    pub music: bool,
    /// The attachments guests may send with a wish.
    pub wish_media: Vec<MediaKind>,
    /// How many wishes the invitation may have.
    pub wishes: Option<u64>,
    /// How many guests may answer; enforced once RSVPs exist.
    pub rsvps: Option<u64>,
    /// The invitation's total storage; enforced once storage is counted.
    pub storage_megabytes: Option<u64>,
    /// How long the invitation stays up after activation, or no end.
    pub days: Option<u32>,
}

impl Limits {
    /// Whether it lets an invitation use the theme; `Allowance::allows_theme` asks this of the active package.
    pub fn allows_theme(&self, slug: &str) -> bool {
        self.themes
            .as_ref()
            .is_none_or(|themes| themes.iter().any(|theme| theme == slug))
    }

    /// How many of the library's themes it allows, so a list naming a theme that no longer exists never counts it.
    pub fn themes_included(&self) -> usize {
        themes::library()
            .iter()
            .filter(|theme| self.allows_theme(&theme.slug))
            .count()
    }
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            themes: None,
            looks: true,
            music: true,
            wish_media: vec![MediaKind::Photo, MediaKind::Audio, MediaKind::Video],
            wishes: None,
            rsvps: None,
            storage_megabytes: None,
            days: None,
        }
    }
}

/// A package customers buy once for an invitation, priced in US dollars.
#[model]
pub struct Package {
    pub id: u64,
    pub slug: String,
    pub name_ar: String,
    pub name_en: String,
    /// In US cents.
    pub price: u64,
    pub limits: Limits,
    pub position: i64,
    pub available: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Package {
    pub async fn find_by_slug(slug: &str) -> laravel::Result<Option<Self>> {
        Self::query().filter(Self::slug.eq(slug)).first().await
    }

    pub async fn in_order() -> laravel::Result<Vec<Self>> {
        Self::query().order_by(Self::position.asc()).get().await
    }

    /// The packages sold now, cheapest first, as the dashboard offers them.
    pub async fn on_sale() -> laravel::Result<Vec<Snapshot>> {
        Ok(Self::sold().await?.iter().map(Self::snapshot).collect())
    }

    /// The packages sold now, cheapest first.
    pub async fn sold() -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::available.eq(true))
            .order_by(Self::position.asc())
            .get()
            .await
    }

    /// The package as it is now, to keep with a purchase.
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            slug: self.slug.clone(),
            name_ar: self.name_ar.clone(),
            name_en: self.name_en.clone(),
            price: self.price,
            currency: Unit::Usd,
            limits: self.limits.clone(),
        }
    }
}

/// A package as it was when it was activated for an invitation, or ordered for one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, db::Json)]
pub struct Snapshot {
    pub slug: String,
    pub name_ar: String,
    pub name_en: String,
    /// In the smallest unit of `currency`; compare and charge `cents()`.
    pub price: u64,
    /// SAR for a package granted before 2027-01-02, which its stored copy doesn't name.
    #[serde(default = "Unit::before_dollars")]
    pub currency: Unit,
    #[serde(default)]
    pub limits: Limits,
}

impl Snapshot {
    /// Its price in US cents, whatever it was granted in.
    pub fn cents(&self) -> u64 {
        money::in_cents(self.price, self.currency)
    }
}
