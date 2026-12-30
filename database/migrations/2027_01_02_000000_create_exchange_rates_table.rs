use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("exchange_rates", |table| {
            table.id();
            table.string("currency").length(3).unique();
            // How much of the currency one SAR buys, in millionths.
            table.big_integer("rate");
            // Pegged to the US dollar, as SAR is, so it never goes stale.
            table.boolean("fixed").default(false);
            table.timestamp("set_at");
            table.timestamps();
        })
        .await?;

    for (currency, rate) in [("AED", 979_333), ("QAR", 970_667), ("BHD", 100_267), ("OMR", 102_533)] {
        db::query!(
            tx,
            "INSERT INTO exchange_rates (currency, rate, fixed, set_at, created_at, updated_at)
             VALUES ({currency}, {rate}, TRUE, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
        )
        .statement()
        .await?;
    }

    Ok(())
}
