use laravel::model::model;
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
}

impl SlugRedirect {
    /// How many subdomains an invitation may have left behind.
    pub const MOST_PER_INVITATION: u64 = 5;

    pub async fn count_for(invitation: &Invitation) -> laravel::Result<u64> {
        Self::query()
            .filter(Self::invitation_id.eq(invitation.id))
            .count()
            .await
    }

    pub async fn find_by_slug(slug: &str) -> laravel::Result<Option<Self>> {
        Self::query().filter(Self::slug.eq(slug)).first().await
    }
}
