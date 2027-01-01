use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Only a new table, so the release before still runs on the migrated database.
    tx.schema()
        .create("site_counts", |table| {
            table.id();
            // The UTC day, as `2027-01-31`.
            table.string("day").length(10);
            table.string("event").length(16);
            // Empty rather than null, so the unique index holds one row per day, event, page, language and source.
            table.string("page").length(96).default("");
            table.string("lang").length(2).default("");
            table.string("source").length(64).default("");
            table.big_integer("count").default(0);
            table.unique(["day", "event", "page", "lang", "source"]);
            // Whether a source was already seen that day, and how many there were, without reading the day's rows.
            table.index(["day", "source"]);
        })
        .await
}
