use laravel::db::seeder;

use crate::models::Wish;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    Wish::factory().count(3).create().await?;
    Wish::factory().approved().count(3).create().await?;

    Ok(())
}
