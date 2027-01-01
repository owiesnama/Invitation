use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Every invitation made before there was a choice is a wedding.
    tx.schema()
        .alter("invitations", |table| {
            table.string("occasion").length(32).default("wedding");
        })
        .await
}
