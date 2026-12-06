use laravel::model::{create, model, update};
use laravel::time::Timestamp;

/// One choice the couple made in the admin panel, such as the invitation's theme.
#[model]
pub struct Setting {
    pub id: u64,
    pub key: String,
    pub value: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Setting {
    pub async fn value_of(key: &str) -> laravel::Result<Option<String>> {
        let setting = Self::query().filter(Self::key.eq(key)).first().await?;

        Ok(setting.map(|setting| setting.value))
    }

    pub async fn remember(key: &str, value: &str) -> laravel::Result<()> {
        match Self::query().filter(Self::key.eq(key)).first().await? {
            Some(mut setting) => {
                update!(setting { value: value }).await?;
            }
            None => {
                create!(Setting { key: key, value: value }).await?;
            }
        }

        Ok(())
    }
}
