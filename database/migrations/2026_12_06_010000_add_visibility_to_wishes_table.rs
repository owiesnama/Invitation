use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("wishes", |table| {
            table.boolean("message_is_public").default(true);
            table.boolean("media_is_public").default(true);
        })
        .await
}
