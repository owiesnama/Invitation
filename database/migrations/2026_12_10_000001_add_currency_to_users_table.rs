use laravel::db::Transaction;

// Dated beside the users' other columns, though written later, so that the account commands still work on a database
// whose move onto the platform stopped part way; `migrate` runs it on databases already past that point too.

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            // Shown beside SAR, approximately; empty for SAR alone.
            table.string("currency").length(3).nullable();
        })
        .await
}
