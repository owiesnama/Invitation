use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("invitations", |table| {
            table.text("draft").nullable();
            table.text("theme_settings").nullable();
            table.string("photo").nullable();
            table.string("music").length(32).nullable();
        })
        .await
}
