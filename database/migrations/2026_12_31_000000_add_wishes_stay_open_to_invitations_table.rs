use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("invitations", |table| {
            table.boolean("wishes_stay_open").default(false);
        })
        .await?;

    // The wedding the platform began with was made before wishes closed after the day, and its guests are still
    // writing, so its couple chose to keep them open.
    db::query!(tx, "UPDATE invitations SET wishes_stay_open = 1 WHERE slug = 'owies-israa'")
        .statement()
        .await?;

    Ok(())
}
