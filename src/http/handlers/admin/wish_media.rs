use laravel::model::update;
use laravel::prelude::*;

use crate::http::handlers::admin::wishes::Moderation;
use crate::models::Wish;

pub async fn update(mut wish: Wish, Valid(moderation): Valid<Moderation>) -> laravel::Result<Redirect> {
    update!(wish {
        media_status: moderation.status
    })
    .await?;

    Ok(Redirect::back())
}
