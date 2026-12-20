use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("wishes", |table| {
            table.boolean("message_is_public").default(true);
            table.boolean("media_is_public").default(true);
        })
        .await
}
