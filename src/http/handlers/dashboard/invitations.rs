use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::admin;
use crate::http::handlers::dashboard::{self, InvitationSummary, overviews, wishes};
use crate::models::{Invitation, InvitationPolicy, InvitationStatus, Package, User};
use crate::support::hosts::Hosts;
use crate::support::{themes, wedding};

#[laravel::input]
#[validate(authenticated)]
pub struct NewInvitation {
    /// The invitation's subdomain.
    #[transform(lowercase)]
    #[validate(required)]
    pub slug: String,
}

#[laravel::input]
#[validate(authorize(InvitationPolicy::update, route("invitation")))]
pub struct DeleteInvitation {
    /// Typed out by hand, so the invitation isn't deleted by a slip.
    #[transform(lowercase)]
    #[validate(required)]
    pub slug: String,
}

/// The invitations the signed-in account owns; with only one, there is nothing to choose, so it opens on the tab its
/// state calls for. A new customer
/// owns none yet and is welcomed by name. Administrators own none, so their home is the administration instead.
#[laravel::auth::page(home)]
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    if user.is_admin() {
        return Ok(redirect!(admin::show).into_response());
    }

    let invitations = user
        .invitations()
        .order_by(Invitation::created_at.desc())
        .order_by(Invitation::id.desc())
        .get()
        .await?;

    if let [only] = invitations.as_slice() {
        return Ok(opening(only).into_response());
    }

    // Archived ones are put away, so they come after the rest, still newest first.
    let (archived, current): (Vec<_>, Vec<_>) = invitations
        .iter()
        .partition(|invitation| invitation.status == InvitationStatus::Archived);
    let invitations: Vec<InvitationSummary> = current.into_iter().chain(archived).map(InvitationSummary::of).collect();

    Ok(inertia::render("Dashboard/Invitations", props! { invitations, customer => user.name }).into_response())
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    refuse_administrators(&user)?;

    Ok(inertia::render(
        "Dashboard/CreateInvitation",
        props! {
            customer => &user.name,
            address => Hosts::current().url_of(SLUG_MARK),
            limit_reached => Invitation::limit_reached(&user).await?,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NewInvitation>,
) -> laravel::Result<Redirect> {
    refuse_administrators(&user)?;

    let invitation = open_at(&user, &form.slug, Invitation::create_for(&user, &form.slug)).await?;

    Ok(redirect!(edit, &invitation).with("status", "invitation-created"))
}

/// Makes a new invitation of the account's at `slug`, a new one or a copy, once the account may have another and
/// the subdomain is free.
pub async fn open_at(
    user: &User,
    slug: &str,
    make: impl Future<Output = laravel::Result<Invitation>>,
) -> laravel::Result<Invitation> {
    // A soft limit: two forms sent at the same moment may both pass.
    if Invitation::limit_reached(user).await? {
        invalid!(slug => "limit");
    }
    if let Some(problem) = Invitation::slug_problem(slug, None).await? {
        invalid!(slug => problem);
    }

    // Another form may take the slug between the check and the insert; the unique index has the last word.
    match make.await {
        Ok(invitation) => Ok(invitation),
        Err(error) if db::is_unique_violation(&error) => invalid!(slug => "taken"),
        Err(error) => Err(error),
    }
}

/// The invitation's bare address, from bookmarks and links from before its tabs: opens the tab its state calls for.
/// A query is the wishes' filters, which the address listed before.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    invitation: Invitation,
    request: Request,
) -> laravel::Result<Redirect> {
    dashboard::authorize(&user, &invitation).await?;

    Ok(match request.full_url().split_once('?') {
        Some((_, query)) if !query.is_empty() => {
            Redirect::to(format!("{}/wishes?{query}", request.path().trim_end_matches('/')))
        }
        _ => opening(&invitation),
    })
}

/// The tab an invitation opens on: the design until its details are first applied, its guests once the wedding day
/// is over, otherwise its overview. Actions redirect to their own tab instead, so their notice isn't spent on a
/// redirect in between.
pub fn opening(invitation: &Invitation) -> Redirect {
    let unpublished = matches!(
        invitation.status,
        InvitationStatus::Draft | InvitationStatus::Unpublished
    );

    if unpublished && invitation.details.is_none() {
        redirect!(edit, invitation)
    } else if invitation.wedding().days_are_over(0) {
        redirect!(wishes::index, invitation)
    } else {
        redirect!(overviews::show, invitation)
    }
}

/// The builder: the invitation's details, theme and look, with a preview that follows every change before it is saved.
pub async fn edit(Authenticated(user): Authenticated<User>, invitation: Invitation) -> laravel::Result<Page> {
    dashboard::authorize(&user, &invitation).await?;

    let draft = invitation.wedding_draft();
    let allowance = invitation.allowance().await?;

    Ok(inertia::render(
        "Dashboard/Builder",
        props! {
            customer => &user.name,
            invitation => InvitationSummary::of(&invitation),
            themes => themes::library(),
            active_theme => invitation.active_theme(),
            look => invitation.look(&invitation.active_theme(), &allowance),
            photo => invitation.photo_version().map(|version| format!("/dashboard/invitations/{}/photo?v={version}", invitation.slug)),
            // What guests hear: none when the package excludes music, whatever was chosen.
            music => invitation.music_for_guests(&allowance),
            // What the package includes, or, before there is one, what each would.
            package => allowance.package(),
            packages => Package::on_sale().await?,
            wedding => invitation.wedding(),
            missing => draft.as_ref().map(|draft| draft.missing()),
            draft,
            // What the preview shows in place of a required field the draft leaves empty.
            placeholder => wedding::placeholder(),
        },
    ))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    invitation: Invitation,
    Valid(form): Valid<DeleteInvitation>,
) -> laravel::Result<Redirect> {
    if Hosts::current().is_kept(&invitation.slug) {
        laravel::abort!(403);
    }
    if form.slug != invitation.slug {
        invalid!(slug => "mismatch");
    }

    let ids = [invitation.id];
    let attachments = Invitation::attachments_of(&ids).await?;

    Invitation::delete_rows(&ids).await?;
    Invitation::delete_files(&ids, &attachments).await;
    inertia::flash("invitation", "deleted")?;

    // Straight to where the dashboard would open, so the notice isn't spent on a redirect in between.
    let left = user.invitations().get().await?;

    Ok(match left.as_slice() {
        [only] => opening(only),
        _ => redirect!(index),
    })
}

/// Where the create page shows the slug being typed, in the address the invitation will have.
pub const SLUG_MARK: &str = "{slug}";

/// Invitations belong to customers; the platform's administrators own none.
fn refuse_administrators(user: &User) -> laravel::Result<()> {
    if user.is_admin() {
        laravel::abort!(403);
    }

    Ok(())
}
