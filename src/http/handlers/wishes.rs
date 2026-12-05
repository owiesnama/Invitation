use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::models::{Wish, WishStatus};

pub const GUEST_WISH: &str = "wish_id";

#[laravel::input]
#[validate(anyone)]
pub struct NewWish {
    #[validate(required, max_length(60))]
    pub name: String,
    #[validate(required, max_length(600))]
    pub message: String,
}

pub async fn store(session: Session, input: ValidRequest<NewWish>) -> laravel::Result<Redirect> {
    let key = format!("wishes:{}", input.request().ip());

    if rate_limit::attempt(&key, Limit::per_minute(6)).await?.is_err() {
        invalid!(message => "throttled");
    }

    let existing = match session.get::<u64>(GUEST_WISH) {
        Some(id) => Wish::find(id).await?,
        None => None,
    };

    // A guest keeps a single wish; editing it sends it back for approval...
    let wish = match existing {
        Some(mut wish) => {
            update!(wish {
                name: &input.name,
                message: &input.message,
                status: WishStatus::Pending,
            })
            .await?;

            wish
        }
        None => {
            create!(Wish {
                name: &input.name,
                message: &input.message,
                status: WishStatus::Pending,
            })
            .await?
        }
    };

    session.put(GUEST_WISH, wish.id);
    inertia::flash("wish", "sent")?;

    Ok(Redirect::back())
}
