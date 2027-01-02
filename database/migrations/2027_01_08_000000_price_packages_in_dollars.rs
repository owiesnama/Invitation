use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Packages are priced in US cents from here on. What was granted before keeps its halalas: an entitlement's
    // `paid_currency` says so, and a stored snapshot without a currency reads as SAR.
    for (slug, price) in [("basic", 500), ("standard", 1_500), ("premium", 2_500)] {
        db::query!(tx, "UPDATE packages SET price = {price}, updated_at = CURRENT_TIMESTAMP WHERE slug = {slug}")
            .statement()
            .await?;
    }

    tx.schema()
        .alter("entitlements", |table| {
            table.string("paid_currency").length(3).default("SAR");
        })
        .await?;

    // Rates were per SAR and are per dollar now: the operator's at the riyal's peg of 3.75, the Gulf's fixed ones at
    // their own pegs, and the riyal itself becomes a shown currency, fixed at its peg.
    db::query!(tx, "UPDATE exchange_rates SET rate = (rate * 375 + 50) / 100 WHERE fixed = FALSE")
        .statement()
        .await?;
    for (currency, rate) in [("AED", 3_672_500), ("QAR", 3_640_000), ("BHD", 376_000), ("OMR", 384_500)] {
        db::query!(tx, "UPDATE exchange_rates SET rate = {rate} WHERE currency = {currency} AND fixed = TRUE")
            .statement()
            .await?;
    }
    db::query!(
        tx,
        "INSERT INTO exchange_rates (currency, rate, fixed, set_at, created_at, updated_at)
         VALUES ('SAR', 3750000, TRUE, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .statement()
    .await?;

    Ok(())
}
