use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("invitations", |table| {
            table.id();
            table.foreign_id("user_id").constrained().restrict_on_delete();
            table.string("slug").length(63).unique();
            table.string("theme").length(63);
            table.text("details").nullable();
            table.timestamps();
        })
        .await?;

    // SQLite can't add a required column to a table that has rows, so the model requires it instead...
    tx.schema()
        .alter("wishes", |table| {
            table.foreign_id("invitation_id").nullable().index();
        })
        .await?;

    // The wedding this app was built for becomes the first invitation, owned by the couple's account.
    tx.query(
        "INSERT INTO invitations (user_id, slug, theme, details, created_at, updated_at)
         SELECT (SELECT id FROM users ORDER BY id LIMIT 1),
                'owies-israa',
                COALESCE((SELECT value FROM settings WHERE key = 'theme'), 'gold'),
                (SELECT value FROM settings WHERE key = 'wedding'),
                CURRENT_TIMESTAMP,
                CURRENT_TIMESTAMP
         WHERE EXISTS (SELECT 1 FROM users)",
    )
    .statement()
    .await?;

    tx.query("UPDATE wishes SET invitation_id = (SELECT MIN(id) FROM invitations) WHERE invitation_id IS NULL")
        .statement()
        .await?;

    let unowned = tx
        .query("SELECT id FROM wishes WHERE invitation_id IS NULL LIMIT 1")
        .select_one()
        .await?;

    if unowned.is_some() {
        return Err(laravel::Error::from(std::io::Error::other(
            "there are wishes but no user to own their invitation; create the couple's account with `admin:create` first",
        )));
    }

    Ok(())
}
