use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use laravel::auth::policy;
use laravel::db;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model, update};
use laravel::prelude::Enum;
use laravel::storage;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::config::services::Invitations;
use crate::models::{
    Allowance, Entitlement, MediaKind, Occasion, Order, OrderStatus, Package, Rsvp, SlugRedirect, User, Wish,
};
use crate::support::hosts::Hosts;
use crate::support::photos::Photo;
use crate::support::themes::{self, Chosen, Look};
use crate::support::wedding::{self, Wedding, WeddingDraft};

/// Who an invitation is for. Only a published one reaches guests; the owner sees it in any of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum InvitationStatus {
    /// Being made: nobody but its owner has seen it.
    Draft,
    Published,
    /// Taken offline by its owner, to publish again.
    Unpublished,
    /// Put away by its owner, who still keeps its wishes.
    Archived,
}

/// One event's invitation, served at its own subdomain and owned by the account that made it.
#[model(route_key = "slug")]
pub struct Invitation {
    pub id: u64,
    pub user_id: u64,
    /// The invitation's subdomain.
    pub slug: String,
    /// What it is for, fixed once it is first published. Changed only through [`Invitation::change_occasion`].
    #[default]
    pub occasion: Occasion,
    pub theme: String,
    /// The details as JSON, once the owner has applied their own; until then guests would see the placeholder.
    #[serde(skip)]
    pub details: Option<String>,
    /// Details as the owner left them in the builder, kept until they are applied. Guests never see them.
    #[serde(skip)]
    pub draft: Option<String>,
    /// The palette and font chosen in each theme that offers them, as JSON.
    #[serde(skip)]
    pub theme_settings: Option<String>,
    /// Where the invitation's photo is stored.
    #[serde(skip)]
    pub photo: Option<String>,
    /// The stored photo's size; empty for one stored before sizes were kept, until `storage:measure` reads it.
    #[serde(skip)]
    pub photo_bytes: Option<u64>,
    /// The music guests may play: empty for the original piece, or another piece's key, or `none`.
    #[serde(skip)]
    pub music: Option<String>,
    #[default]
    pub status: InvitationStatus,
    /// Wishes stay open after the day for as long as the invitation does, instead of closing with the window.
    #[default]
    pub wishes_stay_open: bool,
    /// Whether its couple have turned on guests' answers to whether they will come.
    #[default]
    pub takes_rsvps: bool,
    /// When it stops reaching guests, set by its package; empty for one that doesn't end. Changed only through
    /// [`Invitation::set_expiry`].
    pub expires_at: Option<Timestamp>,
    /// When the couple were told their guests' attachments will be removed, for the period `expires_at` ends.
    #[serde(skip)]
    pub files_notice_sent_at: Option<Timestamp>,
    /// When its guests' attachments were removed, after the period `expires_at` ends.
    #[serde(skip)]
    pub files_removed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub wishes: HasMany<Wish>,
    #[has_many]
    pub rsvps: HasMany<Rsvp>,
}

impl Invitation {
    /// The invitation the single-wedding site became when it moved onto the platform.
    pub const MOVED_IN: &str = "owies-israa";

    pub async fn find_by_slug(slug: &str) -> laravel::Result<Option<Self>> {
        Self::query().filter(Self::slug.eq(slug)).first().await
    }

    /// The invitation that was at `slug` before its owner gave it another subdomain.
    pub async fn renamed_from(slug: &str) -> laravel::Result<Option<Self>> {
        match SlugRedirect::find_by_slug(slug).await? {
            Some(redirect) => Self::find(redirect.invitation_id).await,
            None => Ok(None),
        }
    }

    /// Why an invitation can't be at `slug`: `unavailable` for a subdomain the platform or the configuration keeps
    /// or one that is malformed, `taken` for one another invitation has or had. An invitation may go back to a
    /// subdomain it had itself, which `own` names.
    pub async fn slug_problem(slug: &str, own: Option<&Invitation>) -> laravel::Result<Option<&'static str>> {
        if !Hosts::current().is_available_subdomain(slug) {
            return Ok(Some("unavailable"));
        }
        if Self::find_by_slug(slug).await?.is_some() {
            return Ok(Some("taken"));
        }
        if let Some(redirect) = SlugRedirect::find_by_slug(slug).await?
            && own.is_none_or(|own| own.id != redirect.invitation_id)
        {
            return Ok(Some("taken"));
        }

        Ok(None)
    }

    /// Moves the invitation to `slug`, keeping its current one for guests' links and for no one else. Going back to a
    /// subdomain it had before takes that one out of its redirects.
    pub async fn rename(&mut self, slug: &str) -> laravel::Result<()> {
        let (id, old) = (self.id, self.slug.clone());

        db::transaction(async |tx| {
            db::query!(
                tx,
                "DELETE FROM slug_redirects WHERE invitation_id = {id} AND slug = {slug}"
            )
            .statement()
            .await?;
            db::query!(
                tx,
                "INSERT INTO slug_redirects (invitation_id, slug, created_at, updated_at)
                 VALUES ({id}, {old}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
            )
            .statement()
            .await?;
            db::query!(
                tx,
                "UPDATE invitations SET slug = {slug}, updated_at = CURRENT_TIMESTAMP WHERE id = {id}"
            )
            .statement()
            .await?;

            Ok(())
        })
        .await?;

        self.slug = slug.to_string();

        Ok(())
    }

    /// The details guests see. Ones that are missing or no longer read show the placeholder, never another
    /// invitation's.
    pub fn wedding(&self) -> Wedding {
        let Some(saved) = &self.details else {
            return wedding::placeholder_for(self.occasion);
        };

        let problem = match serde_json::from_str::<Wedding>(saved) {
            Ok(wedding) if wedding.is_named_for(self.occasion) => return wedding,
            Ok(_) => "it lacks its names".to_string(),
            Err(error) => error.to_string(),
        };
        tracing::warn!(
            "The details of `{}` no longer read ({problem}); showing the placeholder.",
            self.slug
        );

        wedding::placeholder_for(self.occasion)
    }

    /// A new draft in the default theme, showing the placeholder until its owner applies details of their own.
    pub async fn create_for(owner: &User, slug: &str) -> laravel::Result<Self> {
        Self::create_in(owner, slug, themes::DEFAULT_THEME, Occasion::default()).await
    }

    /// A new draft for `occasion` in `theme`, such as one chosen from its demo, or the default theme for one the library doesn't have.
    pub async fn create_in(owner: &User, slug: &str, theme: &str, occasion: Occasion) -> laravel::Result<Self> {
        let theme = if themes::exists(theme) {
            theme
        } else {
            themes::DEFAULT_THEME
        };

        create!(owner.invitations() {
            slug,
            theme,
            occasion,
        })
        .await
    }

    /// A new invitation at `slug` with everything the owner made in this one: occasion, theme, looks, details, draft, photo,
    /// music and whether it takes RSVPs. Wishes, RSVPs, guests' files and the share card belong to this one alone;
    /// the copy's card is drawn when it is first asked for. A copy starts as a draft, whatever the original is.
    pub async fn copy_for(&self, owner: &User, slug: &str) -> laravel::Result<Self> {
        let mut copy = create!(owner.invitations() {
            slug,
            occasion: self.occasion,
            theme: self.theme.clone(),
            details: self.details.clone(),
            draft: self.draft.clone(),
            theme_settings: self.theme_settings.clone(),
            music: self.music.clone(),
            takes_rsvps: self.takes_rsvps,
        })
        .await?;

        // A file of its own, so deleting either invitation leaves the other's photo in place.
        if let (Some(path), Some(version)) = (self.photo.as_deref(), self.photo_version()) {
            let to = format!("invitations/{}/photo-{version}.jpg", copy.id);
            // The copy is made by now, so it is kept without the photo, which the builder shows as missing.
            match storage::copy(path, &to).await {
                Ok(()) => {
                    update!(copy {
                        photo: Some(to),
                        photo_bytes: self.photo_bytes
                    })
                    .await?
                }
                Err(error) => tracing::warn!("The photo `{path}` could not be copied to `{}` ({error}).", copy.slug),
            }
        }

        Ok(copy)
    }

    /// A published invitation stops reaching guests once its lifetime is over.
    pub fn is_expired(&self) -> bool {
        self.status == InvitationStatus::Published && self.lifetime_over()
    }

    /// How many days after the wedding day guests may still send, change and take back their wishes.
    pub const WISHES_STAY_OPEN_FOR_DAYS: i64 = 30;

    /// Whether guests may still send wishes, change them or remove their attachment.
    pub fn wishes_open(&self) -> bool {
        self.wishes_stay_open || !self.wedding().days_are_over(Self::WISHES_STAY_OPEN_FOR_DAYS)
    }

    /// Whether guests may still answer or change their answer: while its couple take RSVPs, until the end of the
    /// wedding day where it takes place. `wishes_stay_open` doesn't keep them open.
    pub fn rsvps_open(&self) -> bool {
        self.takes_rsvps && !self.wedding().days_are_over(0)
    }

    pub async fn take_rsvps(&mut self, on: bool) -> laravel::Result<()> {
        update!(self { takes_rsvps: on }).await?;

        Ok(())
    }

    /// Whether its period has ended, whatever its status.
    pub fn lifetime_over(&self) -> bool {
        self.expires_at
            .is_some_and(|expires_at| expires_at <= laravel::now().timestamp())
    }

    /// Sets when its period ends. Each is a new period, so the notice and removal of the last one are forgotten: a
    /// notice sent for one period never removes attachments in another. Written whatever this copy of the row holds,
    /// as the stamps may have been written since it was read.
    pub async fn set_expiry(&mut self, expires_at: Option<Timestamp>) -> laravel::Result<()> {
        let (id, now) = (self.id, laravel::now().timestamp());
        db::query!(
            "UPDATE invitations SET expires_at = {expires_at}, files_notice_sent_at = NULL, files_removed_at = NULL,
             updated_at = {now} WHERE id = {id}"
        )
        .update()
        .await?;

        self.expires_at = expires_at;
        self.files_notice_sent_at = None;
        self.files_removed_at = None;
        self.updated_at = now;

        Ok(())
    }

    /// Whether guests may open it.
    pub fn is_public(&self) -> bool {
        self.status == InvitationStatus::Published && !self.is_expired()
    }

    /// The state the dashboard shows: its status, or `expired` for a published invitation whose lifetime is over.
    pub fn state(&self) -> &'static str {
        if self.is_expired() {
            return "expired";
        }

        match self.status {
            InvitationStatus::Draft => "draft",
            InvitationStatus::Published => "published",
            InvitationStatus::Unpublished => "unpublished",
            InvitationStatus::Archived => "archived",
        }
    }

    /// What keeps the invitation from being published, as keys the dashboard words.
    pub fn publishing_problems(&self, allowance: &Allowance) -> Vec<&'static str> {
        let mut problems = Vec::new();

        if !allowance.can_publish() {
            problems.push("package");
        }
        if !allowance.allows_theme(&self.active_theme()) {
            problems.push("theme");
        }
        if self.details.is_none() {
            problems.push("details");
        }
        if self.lifetime_over() {
            problems.push("expired");
        }

        problems
    }

    pub async fn move_to(&mut self, status: InvitationStatus) -> laravel::Result<()> {
        update!(self { status: status }).await?;

        Ok(())
    }

    /// Whether the account owns as many invitations as one account may, so it can't make another.
    pub async fn limit_reached(owner: &User) -> laravel::Result<bool> {
        let limit = laravel::config().section::<Invitations>().per_account;

        Ok(owner.invitations().count().await? >= limit)
    }

    /// The placeholder's details as JSON, for a new invitation.
    pub fn placeholder_details() -> String {
        serde_json::to_string(&wedding::placeholder()).expect("the placeholder serializes")
    }

    /// Applies details that passed full validation, for guests to see, and lets the draft they came from go.
    pub async fn save_wedding(&mut self, wedding: &Wedding) -> laravel::Result<()> {
        let details = serde_json::to_string(&wedding.clone().only_for(self.occasion))?;

        update!(self {
            details: Some(details),
            draft: None::<String>
        })
        .await?;

        Ok(())
    }

    /// The draft the owner left in the builder, if there is one that still reads.
    pub fn wedding_draft(&self) -> Option<WeddingDraft> {
        let saved = self.draft.as_deref()?;

        serde_json::from_str(saved)
            .inspect_err(|error| tracing::warn!("The draft of `{}` no longer reads ({error}).", self.slug))
            .ok()
    }

    pub async fn save_draft(&mut self, draft: &WeddingDraft) -> laravel::Result<()> {
        let draft = serde_json::to_string(draft)?;

        update!(self { draft: Some(draft) }).await?;

        Ok(())
    }

    pub async fn discard_draft(&mut self) -> laravel::Result<()> {
        update!(self { draft: None::<String> }).await?;

        Ok(())
    }

    /// Whether what it is for may still change: until it is first published, so guests never find it became
    /// another occasion. A copy starts as a draft, and may.
    pub fn can_change_occasion(&self) -> bool {
        self.status == InvitationStatus::Draft
    }

    /// Makes it an invitation for `occasion`. Applied details go back to the draft, so nothing applied for one
    /// occasion is published for another, with the starter text the owner left as it was in the new one's words.
    pub async fn change_occasion(&mut self, occasion: Occasion) -> laravel::Result<()> {
        let applied = self
            .details
            .as_deref()
            .and_then(|details| serde_json::from_str::<WeddingDraft>(details).ok());
        let draft = self
            .wedding_draft()
            .or(applied)
            .map(|draft| {
                serde_json::to_string(&draft.reworded(
                    &wedding::placeholder_for(self.occasion),
                    &wedding::placeholder_for(occasion),
                ))
            })
            .transpose()?;

        update!(self {
            occasion,
            details: None::<String>,
            draft,
        })
        .await?;

        Ok(())
    }

    /// The theme guests see: the couple's choice, or the default when it has since left the library.
    pub fn active_theme(&self) -> String {
        if themes::exists(&self.theme) {
            self.theme.clone()
        } else {
            themes::DEFAULT_THEME.to_string()
        }
    }

    pub async fn activate_theme(&mut self, slug: &str) -> laravel::Result<()> {
        update!(self { theme: slug }).await?;

        Ok(())
    }

    /// The palette and font shown in `theme`: the couple's choice, or the theme's own when the package excludes
    /// choosing them, so a choice made before buying never has to be undone.
    pub fn look(&self, theme: &str, allowance: &Allowance) -> Look {
        let chosen = self.chosen_looks();
        let chosen = chosen.get(theme).filter(|_| allowance.allows_looks());

        themes::find_or_default(theme).look(chosen)
    }

    /// The music guests may play: none when the package excludes it, whatever was chosen.
    pub fn music_for_guests(&self, allowance: &Allowance) -> Option<String> {
        if allowance.allows_music() {
            self.music.clone()
        } else {
            Some("none".to_string())
        }
    }

    /// Whether its lifetime ends before guests stop being able to write, as a package bought early can.
    pub fn ends_before_wishes_close(&self) -> bool {
        let wishes_close = self.wedding().end_of_days_after(Self::WISHES_STAY_OPEN_FOR_DAYS);

        matches!((self.expires_at, wishes_close), (Some(ends), Some(close)) if ends < close)
    }

    /// Whether guests may send no more wishes: every one it has counts, whatever its state, until the couple delete it.
    pub async fn wishes_full(&self, allowance: &Allowance) -> laravel::Result<bool> {
        Ok(allowance.is_full(self.wishes().count().await?))
    }

    /// Whether guests may give no more answers: every one counts, coming or not, until the couple delete it.
    pub async fn rsvps_full(&self, allowance: &Allowance) -> laravel::Result<bool> {
        Ok(allowance.rsvps_full(self.rsvps().count().await?))
    }

    /// The bytes its files take: the couple's photo and its guests' attachments, in one aggregate over the wishes'
    /// `invitation_id` index however many there are. A file not yet measured counts as nothing.
    pub async fn storage_used(&self) -> laravel::Result<StorageUsed> {
        let id = self.id;
        let sums = db::query!(
            "SELECT media_kind, COALESCE(SUM(media_bytes), 0) FROM wishes
             WHERE invitation_id = {id} AND media_kind IS NOT NULL GROUP BY media_kind"
        )
        .select_as::<(MediaKind, i64)>()
        .await?;

        let mut used = StorageUsed {
            photos: self.photo_bytes.unwrap_or(0),
            ..StorageUsed::default()
        };
        for (kind, bytes) in sums {
            let bytes = u64::try_from(bytes).unwrap_or(0);
            match kind {
                MediaKind::Photo => used.photos += bytes,
                MediaKind::Audio => used.audio += bytes,
                MediaKind::Video => used.video += bytes,
            }
        }

        Ok(used)
    }

    /// Whether a file of `bytes` fits in the package's storage, in place of one of `replacing` bytes if it replaces
    /// one. Without a limit, nothing is summed.
    pub async fn has_room_for(
        &self,
        allowance: &Allowance,
        bytes: u64,
        replacing: Option<u64>,
    ) -> laravel::Result<bool> {
        if allowance.storage_limit().is_none() {
            return Ok(true);
        }
        let used = self.storage_used().await?.total();

        Ok(match replacing {
            Some(old) => allowance.has_room_in_place_of(used, old, bytes),
            None => allowance.has_room(used, bytes),
        })
    }

    /// The attachments a guest may send now: what the package includes, or none once its storage is full, unless they
    /// have one to replace, which a file no larger may always do.
    pub async fn media_for_guests(&self, allowance: &Allowance, replacing: bool) -> laravel::Result<Vec<MediaKind>> {
        if !replacing
            && allowance.storage_limit().is_some()
            && allowance.is_storage_full(self.storage_used().await?.total())
        {
            return Ok(Vec::new());
        }

        Ok(allowance.media())
    }

    /// What this invitation may use: its package's limits, or everything before it has one.
    pub async fn allowance(&self) -> laravel::Result<Allowance> {
        Allowance::of(self).await
    }

    /// What the owner picked in each theme, kept apart so a theme change never carries a palette across.
    pub fn chosen_looks(&self) -> BTreeMap<String, Chosen> {
        let Some(saved) = self.theme_settings.as_deref() else {
            return BTreeMap::new();
        };

        serde_json::from_str(saved)
            .inspect_err(|error| tracing::warn!("The theme settings of `{}` no longer read ({error}).", self.slug))
            .unwrap_or_default()
    }

    pub async fn choose_look(&mut self, theme: &str, chosen: Chosen) -> laravel::Result<()> {
        let mut settings = self.chosen_looks();
        settings.insert(theme.to_string(), chosen);
        let settings = serde_json::to_string(&settings)?;

        update!(self {
            theme_settings: Some(settings)
        })
        .await?;

        Ok(())
    }

    /// The part of the photo's file name that changes with the picture, for links that outlive a cached copy.
    pub fn photo_version(&self) -> Option<&str> {
        self.photo.as_deref()?.rsplit_once("/photo-")?.1.strip_suffix(".jpg")
    }

    /// Stores a new photo in place of the old one, whose file is deleted once nothing points to it.
    pub async fn replace_photo(&mut self, photo: &Photo) -> laravel::Result<()> {
        let path = format!("invitations/{}/photo-{}.jpg", self.id, photo.version);
        storage::put(&path, photo.jpeg.as_slice()).await?;
        let before = self.photo.clone().filter(|before| *before != path);

        update!(self {
            photo: Some(path),
            photo_bytes: Some(photo.jpeg.len() as u64)
        })
        .await?;
        Self::delete_photo_file(before).await;

        Ok(())
    }

    pub async fn remove_photo(&mut self) -> laravel::Result<()> {
        let before = self.photo.clone();

        update!(self {
            photo: None::<String>,
            photo_bytes: None::<u64>
        })
        .await?;
        Self::delete_photo_file(before).await;

        Ok(())
    }

    /// Logged rather than raised: the invitation has already let go of the file.
    async fn delete_photo_file(path: Option<String>) {
        let Some(path) = path else {
            return;
        };

        if let Err(error) = storage::delete(&path).await {
            tracing::warn!("The replaced photo `{path}` could not be deleted ({error}) and is left on disk.");
        }
    }

    pub async fn choose_music(&mut self, music: Option<String>) -> laravel::Result<()> {
        update!(self { music: music }).await?;

        Ok(())
    }

    /// The stored files of these invitations' wishes, read before the rows go so [`Invitation::delete_files`] can
    /// find them.
    pub async fn attachments_of(ids: &[u64]) -> laravel::Result<Vec<String>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }

        let paths =
            db::query!("SELECT media_path FROM wishes WHERE media_path IS NOT NULL AND invitation_id IN ({...ids})")
                .select_as::<(String,)>()
                .await?;

        Ok(paths.into_iter().map(|(path,)| path).collect())
    }

    /// Deletes these invitations with their wishes and RSVPs together. Called inside a transaction, it joins it, so the rows
    /// go with the caller's other writes or not at all.
    pub async fn delete_rows(ids: &[u64]) -> laravel::Result<()> {
        if ids.is_empty() {
            return Ok(());
        }

        // Wishes, RSVPs, old subdomains and packages before invitations, as the foreign keys require.
        db::transaction(async |tx| {
            db::query!(tx, "DELETE FROM wishes WHERE invitation_id IN ({...ids})")
                .statement()
                .await?;
            db::query!(tx, "DELETE FROM rsvps WHERE invitation_id IN ({...ids})")
                .statement()
                .await?;
            db::query!(tx, "DELETE FROM slug_redirects WHERE invitation_id IN ({...ids})")
                .statement()
                .await?;
            // Their orders stay, the key unsetting the invitation, for the purchase history and any later refund; an
            // open one is cancelled, as nothing is left to buy.
            update!(Order::query()
                .filter(Order::invitation_id.is_in(ids.iter().copied().map(Some)))
                .filter(Order::status.is_in(OrderStatus::OPEN))
            {
                status: OrderStatus::Cancelled,
                status_at: laravel::now(),
            })
            .await?;
            db::query!(tx, "DELETE FROM entitlements WHERE invitation_id IN ({...ids})")
                .statement()
                .await?;
            db::query!(tx, "DELETE FROM invitations WHERE id IN ({...ids})")
                .statement()
                .await?;

            Ok(())
        })
        .await
    }

    /// Deletes the files of invitations whose rows are gone, for at most [`FILE_DELETION_BOUND`]. Run only after the
    /// rows are committed, so a failure leaves an unused file behind, never a wish without its file. Nothing here fails
    /// the deletion, which has already happened: a failure is logged, and the folders of invitations not finished in
    /// time are logged by id and left to the next `storage:prune`, which quarantines a folder whose invitation no
    /// longer exists. Attachments outside the invitations' folders, which prune never looks at, go first, and any left
    /// are logged by path to be deleted by hand.
    pub async fn delete_files(ids: &[u64], attachments: &[String]) {
        let stall = STALLING.get();
        let bound = if stall.is_some() {
            Duration::from_millis(100)
        } else {
            FILE_DELETION_BOUND
        };
        let elsewhere: Vec<&String> = attachments
            .iter()
            .filter(|path| !ids.iter().any(|id| path.starts_with(&format!("invitations/{id}/"))))
            .collect();
        let finished = AtomicUsize::new(0);

        let deleting = Self::delete_files_in_turn(ids, &elsewhere, &finished, stall);
        if tokio::time::timeout(bound, deleting).await.is_err() {
            let finished = finished.load(Ordering::SeqCst);
            if finished == 0 {
                for path in &elsewhere {
                    tracing::warn!(
                        "The attachment `{path}` of a deleted invitation was not deleted within {bound:?}; prune never looks there, so delete it by hand."
                    );
                }
            }
            let left = &ids[finished.saturating_sub(1)..];
            tracing::warn!(
                "Deleting the files of deleted invitations stopped after {bound:?}; the next `storage:prune --move` quarantines what is left of invitations {left:?}."
            );
        }
    }

    /// Deletes in steps, counting each in `finished`: the attachments outside the invitations' folders first, then
    /// each invitation's folders.
    async fn delete_files_in_turn(ids: &[u64], elsewhere: &[&String], finished: &AtomicUsize, stall: Option<usize>) {
        let stall_at = async |step: usize| {
            if stall == Some(step) {
                std::future::pending::<()>().await;
            }
        };

        stall_at(0).await;
        if !elsewhere.is_empty()
            && let Err(error) = storage::delete_many(elsewhere).await
        {
            let failures: Vec<(String, String)> = match error.downcast_ref::<storage::DeleteFailed>() {
                Some(failed) => failed
                    .failures()
                    .iter()
                    .map(|(path, error)| (path.clone(), error.to_string()))
                    .collect(),
                None => elsewhere
                    .iter()
                    .map(|path| (path.to_string(), error.to_string()))
                    .collect(),
            };
            for (path, error) in failures {
                tracing::warn!(
                    "The attachment `{path}` of a deleted invitation could not be deleted ({error}); prune never looks there, so delete it by hand."
                );
            }
        }
        finished.store(1, Ordering::SeqCst);

        for (done, id) in ids.iter().enumerate() {
            stall_at(done + 1).await;
            for folder in [format!("invitations/{id}"), format!("share-cards/{id}")] {
                if let Err(error) = storage::delete_directory(&folder).await {
                    tracing::warn!("The folder `{folder}` of a deleted invitation could not be deleted ({error}).");
                }
            }
            finished.store(done + 2, Ordering::SeqCst);
        }
    }

    /// Makes deletions on this thread stall once `after` steps have finished (the attachments outside the
    /// invitations' folders are the first, each invitation's folders the next), and give up after a tenth of a second
    /// rather than [`FILE_DELETION_BOUND`], so a test sees what the bound leaves without waiting for it. Until the
    /// returned guard is dropped; a `#[laravel::test]` runs on a current-thread runtime, where the request is handled
    /// too.
    #[doc(hidden)]
    #[must_use]
    pub fn stall_file_deletes(after: usize) -> StallingFileDeletes {
        STALLING.set(Some(after));
        StallingFileDeletes(())
    }
}

/// Deletions stall until this is dropped; see [`Invitation::stall_file_deletes`].
#[doc(hidden)]
pub struct StallingFileDeletes(());

impl Drop for StallingFileDeletes {
    fn drop(&mut self) {
        STALLING.set(None);
    }
}

/// How long deleting an invitation or an account spends on its files before leaving the rest to `storage:prune`, so
/// an account with many files never outlasts the proxy's timeout.
pub const FILE_DELETION_BOUND: Duration = Duration::from_secs(10);

thread_local! {
    static STALLING: Cell<Option<usize>> = const { Cell::new(None) };
}

/// The bytes an invitation's files take, by kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct StorageUsed {
    /// Guests' photos and the couple's own.
    pub photos: u64,
    pub audio: u64,
    pub video: u64,
}

impl StorageUsed {
    pub fn total(&self) -> u64 {
        self.photos + self.audio + self.video
    }
}

pub struct InvitationPolicy;

#[policy]
impl InvitationPolicy {
    pub fn update(user: &User, invitation: &Invitation) -> bool {
        user.id == invitation.user_id
    }
}

/// A published invitation with the placeholder's details applied, as guests' tests expect to find one.
#[factory(Invitation)]
pub struct InvitationFactory;

impl InvitationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Invitation> {
        create!(Invitation {
            user: User::factory(),
            slug: fake.unique().slug(),
            theme: themes::DEFAULT_THEME,
            details: Some(Invitation::placeholder_details()),
            status: InvitationStatus::Published,
        })
    }

    /// With RSVPs turned on by its couple.
    pub fn taking_rsvps(self) -> Self {
        self.state(|invitation, _| invitation.takes_rsvps(true))
    }

    /// With the package activated as `package:grant` would, paid in full.
    pub fn with_package(self, slug: &'static str) -> Self {
        self.after_creating(move |mut invitation| async move {
            let package = Package::find_by_slug(slug)
                .await?
                .unwrap_or_else(|| panic!("there's a package `{slug}`"));
            Entitlement::grant(&mut invitation, &package, package.price, "Granted by a test")
                .await?
                .expect("a new invitation has no package");

            Ok(())
        })
    }
}
