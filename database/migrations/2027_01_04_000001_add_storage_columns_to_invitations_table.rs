use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Only nullable columns, so the release before still runs on the migrated database.
    tx.schema()
        .alter("invitations", |table| {
            table.big_integer("photo_bytes").nullable();
            table.timestamp("files_notice_sent_at").nullable();
            table.timestamp("files_removed_at").nullable();
        })
        .await
}
