use laravel::console::{Console, command};
use laravel::model::create;

use crate::models::User;

/// Create an account that can sign in to the admin panel.
#[command("admin:create")]
pub async fn create_admin(
    /// The admin's display name (asked for when omitted).
    #[arg(long)]
    name: Option<String>,
    /// The email address the admin signs in with (asked for when omitted).
    #[arg(long)]
    email: Option<String>,
    /// The admin's password (asked for when omitted, which keeps it out of your shell history).
    #[arg(long)]
    password: Option<String>,
    console: &mut Console,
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
        console.error(format!("An admin with the email `{email}` already exists."));

        return Ok(());
    }

    create!(User {
        name: &name,
        email: &email,
        password: &password,
    })
    .await?;

    console.info(format!("Admin `{email}` created. Sign in at /admin."));

    Ok(())
}
