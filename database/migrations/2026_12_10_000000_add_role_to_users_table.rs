use laravel::db::{AnyTransaction, col};

// Dated before the invitations migration on purpose: when that one stops for want of an account, the operator runs
// `account:create`, which writes a role, so the column must already be there.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("role").length(20).default("customer").index();
            table.check("users_role_check", col("role").is_in(["customer", "admin"]));
        })
        .await?;

    // Every account so far was made on the server by its operator, with no email to confirm, and belongs to a
    // couple: they stay customers, and count as verified so the dashboard's verification gate lets them in.
    tx.query("UPDATE users SET email_verified_at = COALESCE(email_verified_at, created_at, CURRENT_TIMESTAMP)")
        .statement()
        .await?;

    Ok(())
}
