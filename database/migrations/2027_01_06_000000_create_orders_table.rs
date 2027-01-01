use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            // Every key but the package's is unset when its row goes, so an order outlives its invitation, its
            // account and the entitlement it activated, and deleting any of them never fails on it.
            table.foreign_id("user_id").nullable().index().constrained().null_on_delete();
            table.foreign_id("invitation_id").nullable().index().constrained().null_on_delete();
            table.string("invitation_address");
            table.foreign_id("package_id").constrained();
            // The package as it is bought, as JSON: activation uses this, never the package as it is by then.
            table.json("snapshot");
            // In halalas.
            table.integer("due");
            table
                .foreign_id("replaces_id")
                .nullable()
                .index()
                .references("entitlements")
                .null_on_delete();
            table.string("replaces_reason").length(20).nullable();
            table.timestamp("starts_at").nullable();
            table.integer("days").nullable();
            // In the smallest unit of the currency Paddle is asked to charge.
            table.integer("charged_amount");
            table.string("charged_currency").length(3);
            table.integer("paddle_total").nullable();
            table.integer("paddle_tax").nullable();
            table.string("paddle_currency").length(3).nullable();
            table.string("paddle_transaction_id").length(64).nullable().unique();
            table.string("status").length(20);
            table.timestamp("status_at");
            table
                .foreign_id("entitlement_id")
                .nullable()
                .index()
                .references("entitlements")
                .null_on_delete();
            table.timestamp("activated_at").nullable();
            table.integer("refunded_charged").default(0);
            table.timestamp("refund_requested_at").nullable();
            table.string("problem").length(30).nullable();
            table.timestamps();
        })
        .await?;

    // The schema builder has no partial index: at most one open order per invitation.
    db::query!(
        tx,
        "CREATE UNIQUE INDEX orders_open ON orders (invitation_id) WHERE status IN ('pending', 'failed')"
    )
    .statement()
    .await?;

    Ok(())
}
