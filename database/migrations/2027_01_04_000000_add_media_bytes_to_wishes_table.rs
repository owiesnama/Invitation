use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Empty until measured: an attachment stored before sizes were recorded counts as nothing until `storage:measure`.
    tx.schema()
        .alter("wishes", |table| {
            table.big_integer("media_bytes").nullable();
        })
        .await
}
