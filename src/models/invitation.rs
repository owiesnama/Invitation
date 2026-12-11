use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model, update};
use laravel::time::Timestamp;

use crate::models::{User, Wish};
use crate::support::themes;
use crate::support::wedding::{self, Wedding};

/// One event's invitation, served at its own subdomain and owned by the account that made it.
#[model(route_key = "slug")]
pub struct Invitation {
    pub id: u64,
    pub user_id: u64,
    /// The invitation's subdomain.
    pub slug: String,
    pub theme: String,
    /// The details as JSON. An invitation is created with the placeholder's.
    #[serde(skip)]
    pub details: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub wishes: HasMany<Wish>,
}

impl Invitation {
    /// The invitation the single-wedding site became when it moved onto the platform.
    pub const MOVED_IN: &str = "owies-israa";

    pub async fn find_by_slug(slug: &str) -> laravel::Result<Option<Self>> {
        Self::query().filter(Self::slug.eq(slug)).first().await
    }

    /// The details guests see. Ones that are missing or no longer read show the placeholder, never another
    /// invitation's.
    pub fn wedding(&self) -> Wedding {
        let Some(saved) = &self.details else {
            return wedding::placeholder();
        };

        serde_json::from_str(saved).unwrap_or_else(|error| {
            tracing::warn!(
                "The details of `{}` no longer read ({error}); showing the placeholder.",
                self.slug
            );

            wedding::placeholder()
        })
    }

    /// The placeholder's details as JSON, for a new invitation.
    pub fn placeholder_details() -> String {
        serde_json::to_string(&wedding::placeholder()).expect("the placeholder serializes")
    }

    pub async fn save_wedding(&mut self, wedding: &Wedding) -> laravel::Result<()> {
        let details = serde_json::to_string(wedding)?;

        update!(self { details: Some(details) }).await?;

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
}

pub struct InvitationPolicy;

#[policy]
impl InvitationPolicy {
    pub fn update(user: &User, invitation: &Invitation) -> bool {
        user.id == invitation.user_id
    }
}

#[factory(Invitation)]
pub struct InvitationFactory;

impl InvitationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Invitation> {
        create!(Invitation {
            user: User::factory(),
            slug: fake.unique().slug(),
            theme: themes::DEFAULT_THEME,
            details: Some(Invitation::placeholder_details()),
        })
    }
}
