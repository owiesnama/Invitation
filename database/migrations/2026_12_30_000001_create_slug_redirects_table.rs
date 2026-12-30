use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("slug_redirects", |table| {
            table.id();
            table.foreign_id("invitation_id").constrained().cascade_on_delete();
            table.string("slug").length(63).unique();
            table.timestamps();
        })
        .await
}
