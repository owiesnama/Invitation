use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("payment_events", |table| {
            table.id();
            // Only ids, the type and the outcome, never the payload, which holds the buyer's details.
            table.string("paddle_event_id").length(64).unique();
            table.string("event_type").length(60);
            table.timestamp("occurred_at");
            table
                .foreign_id("order_id")
                .nullable()
                .index()
                .constrained()
                .null_on_delete();
            table.string("outcome").length(20);
            table.timestamp("created_at").index();
        })
        .await
}
