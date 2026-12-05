use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("wishes", |table| {
            table.id();
            table.string("name").length(60);
            table.text("message");
            table.string("status").length(16).default("pending").index();
            table.timestamps();
        })
        .await
}
