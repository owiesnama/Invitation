use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::dashboard::{self, InvitationSummary, invitations};
use crate::models::{Invitation, User};
use crate::support::hosts::Hosts;

/// The Settings tab: the invitation's address, copying it, archiving it and deleting it.
pub async fn show(Authenticated(user): Authenticated<User>, invitation: Invitation) -> laravel::Result<Page> {
    dashboard::authorize(&user, &invitation).await?;

    let allowance = invitation.allowance().await?;
    // An invitation the configuration serves elsewhere has guests depending on it at a domain of its own, which
    // names its subdomain: only the operator renames, archives or deletes it.
    let kept = Hosts::current().is_kept(&invitation.slug);

    Ok(inertia::render(
        "Dashboard/Settings",
        props! {
            customer => &user.name,
            invitation => InvitationSummary::of(&invitation),
            can_change_address => !kept,
            can_archive => !kept,
            can_delete => !kept,
            // Archiving one published before packages existed means it can't be published again without one.
            needs_package => !allowance.can_publish(),
            // Where a copy would be served, and whether the account may have another invitation.
            address => Hosts::current().url_of(invitations::SLUG_MARK),
            can_copy => !Invitation::limit_reached(&user).await?,
            // Deleting it takes its package with it, unrefunded, so the form says so.
            has_package => allowance.package().is_some(),
        },
    ))
}
