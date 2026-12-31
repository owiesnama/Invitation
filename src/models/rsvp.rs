use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Invitation;

/// A guest's answer to whether they will come, and how many they will be.
#[model]
pub struct Rsvp {
    pub id: u64,
    #[serde(skip)]
    pub invitation_id: u64,
    pub name: String,
    pub attending: bool,
    /// How many people come, the guest included: 0 for one who isn't coming.
    pub guests: u64,
    /// For the couple alone.
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub invitation: BelongsTo<Invitation>,
}

#[factory(Rsvp)]
pub struct RsvpFactory;

impl RsvpFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Rsvp> {
        create!(Rsvp {
            invitation: Invitation::factory(),
            name: fake.name(),
            attending: true,
            guests: 2,
            note: None,
        })
    }

    pub fn declined(self) -> Self {
        self.state(|rsvp, _| rsvp.attending(false).guests(0))
    }
}
