use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Invitation;

/// A subdomain an invitation had before its owner changed it. Guests' old links still reach the invitation
/// through it, and no other invitation may take it.
#[model]
pub struct SlugRedirect {
    pub id: u64,
    pub invitation_id: u64,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub invitation: BelongsTo<Invitation>,
}

impl SlugRedirect {
    pub async fn find_by_slug(slug: &str) -> laravel::Result<Option<Self>> {
        Self::query().filter(Self::slug.eq(slug)).first().await
    }
}
