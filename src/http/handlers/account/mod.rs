pub mod email;
pub mod other_sessions;
pub mod password;
pub mod profile;

use laravel::auth::{Auth, MustVerifyEmail};
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::storage;
use laravel::validation::invalid;

use crate::http::handlers::{home, wishes};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteAccount {
    #[validate(required, current_password)]
    password: Password,
    /// Typed out by hand, so the account isn't deleted by a slip.
    #[transform(lowercase)]
    #[validate(required)]
    email: String,
}

/// The account's own settings. Reachable before the address is confirmed, so a mistyped one can be fixed.
pub async fn show(Authenticated(user): Authenticated<User>) -> Page {
    inertia::render(
        "Account",
        props! {
            name => &user.name,
            email => &user.email,
            verified => user.has_verified_email(),
            can_delete => !user.is_admin(),
        },
    )
}

/// Deletes the account with every invitation it owns, their guests' wishes and stored files, and its sessions.
pub async fn destroy(
    auth: Auth<User>,
    inertia: Inertia,
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<DeleteAccount>,
) -> laravel::Result<Redirect> {
    // The platform's administrators are removed on the server, where nobody can remove the last one by accident.
    if user.is_admin() {
        laravel::abort!(403);
    }
    if form.email != user.email {
        invalid!(email => "mismatch");
    }

    let id = user.id;
    let invitations: Vec<u64> = db::query!("SELECT id FROM invitations WHERE user_id = {id}")
        .select_as::<(u64,)>()
        .await?
        .into_iter()
        .map(|(invitation,)| invitation)
        .collect();
    let attachments: Vec<String> = db::query!(
        "SELECT media_path FROM wishes
         WHERE media_path IS NOT NULL AND invitation_id IN (SELECT id FROM invitations WHERE user_id = {id})"
    )
    .select_as::<(String,)>()
    .await?
    .into_iter()
    .map(|(path,)| path)
    .collect();

    // Wishes before invitations before the account, as the foreign keys require.
    db::transaction(async |tx| {
        db::query!(
            tx,
            "DELETE FROM wishes WHERE invitation_id IN (SELECT id FROM invitations WHERE user_id = {id})"
        )
        .statement()
        .await?;
        db::query!(tx, "DELETE FROM invitations WHERE user_id = {id}")
            .statement()
            .await?;
        db::query!(tx, "DELETE FROM sessions WHERE user_id = {id}")
            .statement()
            .await?;
        db::query!(tx, "DELETE FROM users WHERE id = {id}").statement().await?;

        Ok(())
    })
    .await?;

    // Files go once the rows are gone, so a failure leaves an unused file behind, never a wish without its file.
    for path in &attachments {
        wishes::delete_unused(path).await;
    }
    for invitation in invitations {
        for folder in [format!("invitations/{invitation}"), format!("share-cards/{invitation}")] {
            if let Err(error) = storage::delete_directory(&folder).await {
                tracing::warn!("The folder `{folder}` of a deleted account could not be deleted ({error}).");
            }
        }
    }

    auth.logout().await?;
    inertia.clear_history();

    Ok(redirect!(home::show).with("status", "account-deleted"))
}
