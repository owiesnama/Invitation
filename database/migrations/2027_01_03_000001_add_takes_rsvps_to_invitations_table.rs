use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Off for every invitation, the wedding the platform began with included, until its couple turn them on.
    tx.schema()
        .alter("invitations", |table| {
            table.boolean("takes_rsvps").default(false);
        })
        .await
}
