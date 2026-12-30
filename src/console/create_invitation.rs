use laravel::console::{Console, command};

use crate::models::{Invitation, User};
use crate::support::hosts::Hosts;

/// Create an invitation for an account, as the dashboard's create page does, for setups made on the server.
#[command("invitation:create")]
pub async fn create_invitation(
    /// The invitation's subdomain: lowercase letters, digits and hyphens.
    slug: String,
    /// The email address of the account that owns it.
    #[arg(long)]
    owner: String,
    /// Create it even when the account already owns as many invitations as one account may.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let slug = slug.to_lowercase();

    let hosts = Hosts::current();

    match Invitation::slug_problem(&slug, None).await? {
        Some("taken") => {
            console.error(format!(
                "The subdomain `{slug}` is taken: another invitation has it, or had it."
            ));

            return Ok(());
        }
        Some(_) => {
            console.error("A slug is 3 to 63 lowercase letters, digits and hyphens, doesn't start or end with a hyphen, and isn't one the platform keeps (such as `www` or `admin`) or one INVITATION_DOMAINS or PLATFORM_HOME_INVITATION names.");

            return Ok(());
        }
        None => {}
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

    if !force && Invitation::limit_reached(&owner).await? {
        console.error(format!(
            "`{}` already owns as many invitations as one account may; pass --force to create it anyway.",
            owner.email
        ));

        return Ok(());
    }

    let invitation = Invitation::create_for(&owner, &slug).await?;

    console.info(format!(
        "Draft invitation created; it will be at {} once its owner publishes it.",
        hosts.invitation_url(&invitation)
    ));

    Ok(())
}
