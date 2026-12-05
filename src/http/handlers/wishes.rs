use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::models::{Wish, WishStatus};

pub const GUEST_WISH_ID_SESSION_KEY: &str = "guest_wish_id";

#[laravel::input(fills = Wish)]
#[validate(anyone)]
pub struct WishSubmission {
    #[validate(required, max_length(60))]
    pub name: String,
    #[validate(required, max_length(600))]
    pub message: String,
}

#[laravel::input(fills = Wish)]
#[validate(anyone)]
pub struct WishEdit {
    #[validate(required, max_length(60))]
    pub name: String,
    #[validate(required, max_length(600))]
    pub message: String,
}

pub async fn store(session: Session, submission: ValidRequest<WishSubmission>) -> laravel::Result<Redirect> {
    let (submission, request) = submission.into_parts();

    allow_another_attempt(&request).await?;

    if own_wish(&session).await?.is_some() {
        invalid!(wish => "already_sent");
    }

    let wish = create!(Wish {
        status: WishStatus::Pending,
        ..submission
    })
    .await?;

    session.put(GUEST_WISH_ID_SESSION_KEY, wish.id);
    inertia::flash("wish", "sent")?;

    Ok(Redirect::back())
}

pub async fn update(session: Session, edit: ValidRequest<WishEdit>) -> laravel::Result<Redirect> {
    let (edit, request) = edit.into_parts();

    allow_another_attempt(&request).await?;

    let Some(wish) = own_wish(&session).await? else {
        invalid!(wish => "not_editable");
    };

    resubmit_for_review(wish, edit).await?;
    inertia::flash("wish", "updated")?;

    Ok(Redirect::back())
}

/// The wish this browser session sent, if it still exists.
pub async fn own_wish(session: &Session) -> laravel::Result<Option<Wish>> {
    match session.get::<u64>(GUEST_WISH_ID_SESSION_KEY) {
        Some(id) => Wish::find(id).await,
        None => Ok(None),
    }
}

async fn resubmit_for_review(mut wish: Wish, edit: WishEdit) -> laravel::Result<()> {
    update!(wish {
        status: WishStatus::Pending,
        ..edit
    })
    .await?;

    Ok(())
}

async fn allow_another_attempt(request: &Request) -> laravel::Result<()> {
    let attempts = format!("wishes:{}", request.ip());

    if rate_limit::attempt(&attempts, Limit::per_minute(6)).await?.is_err() {
        invalid!(wish => "throttled");
    }

    Ok(())
}
