use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("entitlements", |table| {
            table.id();
            table.foreign_id("invitation_id").constrained().cascade_on_delete();
            // Empty for one given without a package, such as the wedding the platform began with.
            table.foreign_id("package_id").nullable().constrained();
            // The package as it was when activated, as JSON: only this decides what the invitation may use.
            table.text("snapshot");
            // In halalas.
            table.integer("paid");
            table.string("source").length(20);
            table.text("note");
            table.timestamp("started_at");
            table.timestamp("ended_at").nullable();
            table.string("end_reason").length(20).nullable();
            table.timestamps();
        })
        .await?;

    // The schema builder has no partial index: at most one entitlement that hasn't ended per invitation.
    db::query!(
        tx,
        "CREATE UNIQUE INDEX entitlements_active ON entitlements (invitation_id) WHERE ended_at IS NULL"
    )
    .statement()
    .await?;

    // The wedding the platform began with keeps everything it had, with no end. A database without it gets nothing.
    let snapshot = r#"{"slug":"complimentary","name_ar":"مجانية","name_en":"Complimentary","price":0,"limits":{"themes":null,"looks":true,"music":true,"wish_media":["photo","audio","video"],"wishes":null,"rsvps":null,"storage_megabytes":null,"days":null}}"#;
    db::query!(
        tx,
        "INSERT INTO entitlements (invitation_id, snapshot, paid, source, note, started_at, created_at, updated_at)
         SELECT id, {snapshot}, 0, 'complimentary', 'The wedding the platform began with', CURRENT_TIMESTAMP,
                CURRENT_TIMESTAMP, CURRENT_TIMESTAMP
         FROM invitations WHERE slug = 'owies-israa'"
    )
    .statement()
    .await?;

    Ok(())
}
