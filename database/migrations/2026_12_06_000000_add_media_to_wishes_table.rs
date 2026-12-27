use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("wishes", |table| {
            table.string("media_kind").length(16).nullable();
            table.string("media_path").nullable();
            table.string("media_status").length(16).default("pending");
        })
        .await
}
