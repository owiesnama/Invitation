use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum WishStatus {
    Pending,
    Approved,
    Rejected,
}

#[model]
pub struct Wish {
    pub id: u64,
    pub name: String,
    pub message: String,
    pub status: WishStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Wish)]
pub struct WishFactory;

impl WishFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Wish> {
        create!(Wish {
            name: fake.name(),
            message: fake.sentence(),
            status: WishStatus::Pending,
        })
    }

    pub fn approved(self) -> Self {
        self.state(|wish, _| wish.status(WishStatus::Approved))
    }
}
