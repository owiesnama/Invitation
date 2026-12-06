use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("wishes", |table| {
            table.string("media_kind").length(16).nullable();
            table.string("media_path").nullable();
            table.string("media_status").length(16).default("pending");
        })
        .await
}
