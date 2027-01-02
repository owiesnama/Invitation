use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("paddle_prices", |table| {
            table.id();
            // `sandbox` or `live`: two accounts with ids of their own, which never mix.
            table.string("environment").length(10).index();
            // The package's slug, and the slug of the one upgraded from, as the price's `custom_data` in Paddle has them.
            table.string("package");
            table.string("upgrade_from").nullable();
            table.string("paddle_product_id").length(64);
            table.string("paddle_price_id").length(64).unique();
            // What the price was created at, in the currency's smallest unit.
            table.integer("amount");
            table.string("currency").length(3);
            table.timestamp("archived_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .alter("orders", |table| {
            // The catalog price the order's transaction was created with, or none for a one-off price.
            table.string("paddle_price_id").length(64).nullable();
        })
        .await
}
