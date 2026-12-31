use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("rsvps", |table| {
            table.id();
            table
                .foreign_id("invitation_id")
                .index()
                .constrained()
                .cascade_on_delete();
            table.string("name").length(60);
            table.boolean("attending");
            // The guest included; 0 for one who isn't coming.
            table.integer("guests");
            table.string("note").length(300).nullable();
            table.timestamps();
        })
        .await
}
