use laravel::console::{Console, command};
use laravel::model::create;

use crate::models::{Invitation, User};
use crate::support::{hosts::Hosts, themes};

/// Create an invitation for an account, until customers can make their own from the dashboard.
#[command("invitation:create")]
pub async fn create_invitation(
    /// The invitation's subdomain: lowercase letters, digits and hyphens.
    slug: String,
    /// The email address of the account that owns it.
    #[arg(long)]
    owner: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let slug = slug.to_lowercase();

    if !is_subdomain(&slug) {
        console.error("A slug is 3 to 63 lowercase letters, digits and hyphens, doesn't start or end with a hyphen, and isn't one the platform keeps (such as `www` or `admin`).");

        return Ok(());
    }

    if Invitation::find_by_slug(&slug).await?.is_some() {
        console.error(format!("The invitation `{slug}` already exists."));

        return Ok(());
    }

    let Some(owner) = User::query()
        .filter(User::email.eq(owner.to_lowercase()))
        .first()
        .await?
    else {
        console.error(format!(
            "There's no account with the email `{owner}`; create it with `account:create`."
        ));

        return Ok(());
    };

    if owner.is_admin() {
        console.error(format!(
            "`{}` is an administrator; invitations belong to customers. Create one with `account:create`.",
            owner.email
        ));

        return Ok(());
    }

    let invitation = create!(owner.invitations() {
        slug: &slug,
        theme: themes::DEFAULT_THEME,
        details: Some(Invitation::placeholder_details()),
    })
    .await?;

    console.info(format!(
        "Invitation created at {}.",
        Hosts::current().invitation_url(&invitation)
    ));

    Ok(())
}

/// Subdomains the platform keeps for itself.
const RESERVED: [&str; 10] = [
    "www",
    "app",
    "admin",
    "api",
    "mail",
    "static",
    "assets",
    "dashboard",
    "login",
    "help",
];

fn is_subdomain(slug: &str) -> bool {
    !RESERVED.contains(&slug)
        && (3..=63).contains(&slug.len())
        && slug
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        && !slug.starts_with('-')
        && !slug.ends_with('-')
}
