pub mod currency;
pub mod email;
pub mod other_sessions;
pub mod password;
pub mod profile;

use laravel::auth::{Auth, MustVerifyEmail};
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::Lang;
use crate::http::handlers::dashboard::InvitationSummary;
use crate::http::handlers::marketing;
use crate::models::{Entitlement, Invitation, User};
use crate::support::hosts::Hosts;
use crate::support::money;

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

/// The account's own settings, in sections: the profile, security, packages and, last, deleting it. Reachable before
/// the address is confirmed, so a mistyped one can be fixed.
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    // The dashboard's header and the links to its Package tabs once it opens for them; administrators and an
    // unconfirmed address keep the page's own links.
    let customer = (user.has_verified_email() && !user.is_admin()).then_some(&user.name);
    let invitations = match customer {
        Some(_) => {
            user.invitations()
                .order_by(Invitation::created_at.desc())
                .order_by(Invitation::id.desc())
                .get()
                .await?
        }
        None => Vec::new(),
    };

    Ok(inertia::render(
        "Account",
        props! {
            customer,
            // Each one's packages are on its Package tab, until purchases are kept here.
            invitations => invitations.iter().map(InvitationSummary::of).collect::<Vec<_>>(),
            name => &user.name,
            email => &user.email,
            verified => user.has_verified_email(),
            can_delete => !user.is_admin(),
            currency => &user.currency,
            currencies => money::SHOWN,
            // Their packages go with them, unrefunded, so the form says so.
            packages_owned => Entitlement::active_count_for(&user).await?,
        },
    ))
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

    // Everything is read and deleted in one transaction, so an invitation made meanwhile in another tab goes too,
    // and the account goes all at once or not at all.
    let (invitations, attachments) = db::transaction(async |tx| {
        let owned = db::query!(tx, "SELECT id, slug FROM invitations WHERE user_id = {id}")
            .select_as::<(u64, String)>()
            .await?;
        // An invitation the configuration serves at a domain of its own or as the home page is deleted only by the
        // operator, as from the dashboard: its guests depend on it.
        if owned.iter().any(|(_, slug)| Hosts::current().is_kept(slug)) {
            invalid!(email => "kept");
        }
        let invitations: Vec<u64> = owned.into_iter().map(|(invitation, _)| invitation).collect();
        let attachments = Invitation::attachments_of(&invitations).await?;

        // The invitations before the account, as the foreign keys require.
        Invitation::delete_rows(&invitations).await?;
        db::query!(tx, "DELETE FROM sessions WHERE user_id = {id}")
            .statement()
            .await?;
        db::query!(tx, "DELETE FROM users WHERE id = {id}").statement().await?;

        Ok((invitations, attachments))
    })
    .await?;

    Invitation::delete_files(&invitations, &attachments).await;

    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to(marketing::landing(Lang::Ar, "")).with("status", "account-deleted"))
}
