use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("invitations", |table| {
            table.string("status").length(16).default("draft");
            table.timestamp("expires_at").nullable();
        })
        .await?;

    // Every invitation made before publishing existed is already public to its guests, so it stays that way.
    db::query!(tx, "UPDATE invitations SET status = 'published'")
        .statement()
        .await?;

    Ok(())
}
