use laravel::console::{Console, command};

use crate::models::Role;

use super::create_admin::create_account as create;

/// Create a verified customer account, for support or before sign-up is open.
#[command("account:create")]
pub async fn create_account(
    /// The customer's display name (asked for when omitted).
    #[arg(long)]
    name: Option<String>,
    /// The email address they sign in with (asked for when omitted).
    #[arg(long)]
    email: Option<String>,
    /// Their password (asked for when omitted, which keeps it out of your shell history).
    #[arg(long)]
    password: Option<String>,
    console: &mut Console,
) -> laravel::Result<()> {
    create(console, Role::Customer, name, email, password).await
}
