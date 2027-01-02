use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Nullable, or false by default, for nothing pending, so the release before still runs on the migrated database.
    tx.schema()
        .alter("invitations", |table| {
            table.string("draft_theme").nullable();
            table.text("draft_theme_settings").nullable();
            table.string("draft_music").nullable();
            table.string("draft_photo").nullable();
            table.big_integer("draft_photo_bytes").nullable();
            table.boolean("draft_photo_removed").default(false);
        })
        .await
}
