use laravel::console::{Console, command};
use laravel::model::create;

use crate::models::{Role, User};

/// Create a platform administrator. Administrators run the platform and own no invitations; customers sign up
/// themselves, or are made with `account:create`.
#[command("admin:create")]
pub async fn create_admin(
    /// The administrator's display name (asked for when omitted).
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
    create_account(console, Role::Admin, name, email, password).await
}

/// Ask for whatever the command line left out, then create a verified account with the role.
pub(super) async fn create_account(
    console: &mut Console,
    role: Role,
    name: Option<String>,
    email: Option<String>,
    password: Option<String>,
) -> laravel::Result<()> {
    let name = match name {
        Some(name) => name,
        None => console.ask("Name").required(true).await?,
    };
    let email = match email {
        Some(email) => email,
        None => console.ask("Email address").required(true).await?,
    }
    .to_lowercase();
    let password = match password {
        Some(password) => password,
        None => console.password("Password").required(true).await?,
    };

    if User::query().filter(User::email.eq(&email)).exists().await? {
        console.error(format!("An account with the email `{email}` already exists."));

        return Ok(());
    }

    // Made by the server's operator, so there is no address to confirm.
    create!(User {
        name: &name,
        email: &email,
        password: &password,
        role: role,
        email_verified_at: laravel::now(),
    })
    .await?;

    let kind = match role {
        Role::Admin => "Administrator",
        Role::Customer => "Account",
    };
    console.info(format!("{kind} `{email}` created. Sign in at /login."));

    Ok(())
}
