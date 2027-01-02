use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::Serialize;

use crate::http::handlers::admin;
use crate::http::handlers::dashboard::{self, InvitationSummary, overviews, wishes};
use crate::models::{Allowance, Invitation, InvitationPolicy, InvitationStatus, Occasion, Package, User, WishStatus};
use crate::support::hosts::Hosts;
use crate::support::share_card::ShareCard;
use crate::support::themes;
use crate::support::wedding::{self, WeddingDraft};

#[laravel::input]
#[validate(authenticated)]
pub struct NewInvitation {
    /// The invitation's subdomain.
    #[transform(lowercase)]
    #[validate(required)]
    pub slug: String,
    /// The theme to start in, picked on the page or from a demo; one the library doesn't have starts in the default.
    pub theme: Option<String>,
    /// What it is for; a wedding when the form doesn't say.
    pub occasion: Option<Occasion>,
    /// What the customer tried an invitation with on the landing page, if anything, for the draft to start from.
    #[validate(max_length(120).message("اكتب :max حرفاً على الأكثر."))]
    pub groom: Option<String>,
    #[validate(max_length(120).message("اكتب :max حرفاً على الأكثر."))]
    pub bride: Option<String>,
    #[validate(invalid = "اختر اليوم من التقويم.")]
    pub day: Option<Date>,
}

#[laravel::query]
pub struct StartIn {
    /// The theme a demo's «استخدم هذا التصميم» chose, to preselect.
    pub theme: Option<String>,
    /// The occasion that demo was for.
    pub occasion: Option<String>,
}

/// A theme as the create page's picker shows it.
#[derive(Serialize)]
struct ThemeChoice {
    slug: &'static str,
    name: &'static str,
    swatches: &'static [String],
}

#[laravel::input]
#[validate(authorize(InvitationPolicy::update, route("invitation")))]
pub struct DeleteInvitation {
    /// Typed out by hand, so the invitation isn't deleted by a slip.
    #[transform(lowercase)]
    #[validate(required)]
    pub slug: String,
}

/// The invitations the signed-in account owns, each with its picture, wedding day, state, last change and next step.
/// A new customer owns none yet and is welcomed by name. Administrators own none, so their home is the administration
/// instead.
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

    // Archived ones are put away, so they come after the rest, still newest first.
    let (archived, current): (Vec<_>, Vec<_>) = invitations
        .iter()
        .partition(|invitation| invitation.status == InvitationStatus::Archived);
    let mut cards = Vec::with_capacity(invitations.len());
    for invitation in current.into_iter().chain(archived) {
        cards.push(InvitationCard::of(invitation).await?);
    }

    Ok(inertia::render(
        "Dashboard/Invitations",
        props! { invitations => cards, customer => user.name },
    )
    .into_response())
}

/// An invitation as the list shows it.
#[derive(Serialize)]
pub struct InvitationCard {
    #[serde(flatten)]
    summary: InvitationSummary,
    /// The wedding day once details are applied; a placeholder's day isn't theirs.
    day: Option<Date>,
    updated_at: Timestamp,
    /// Its link preview picture, in its active theme.
    card_url: String,
    /// The Overview's next step, so the card offers what the invitation needs.
    next: &'static str,
}

impl InvitationCard {
    async fn of(invitation: &Invitation) -> laravel::Result<Self> {
        let allowance = invitation.allowance().await?;
        let pending = wishes::count(invitation, WishStatus::Pending).await?;

        Ok(Self {
            summary: InvitationSummary::of(invitation),
            day: invitation.details.as_ref().map(|_| invitation.wedding().day),
            updated_at: invitation.updated_at,
            card_url: format!(
                "/dashboard/invitations/{}/share-card?v={}",
                invitation.slug,
                card_version(invitation, &allowance)?
            ),
            next: overviews::next_step(invitation, &invitation.publishing_problems(&allowance), pending),
        })
    }
}

pub async fn create(Authenticated(user): Authenticated<User>, Query(start): Query<StartIn>) -> laravel::Result<Page> {
    refuse_administrators(&user)?;

    let choices: Vec<ThemeChoice> = themes::library()
        .iter()
        .map(|theme| ThemeChoice {
            slug: &theme.slug,
            name: &theme.name.ar,
            swatches: &theme.swatches,
        })
        .collect();

    Ok(inertia::render(
        "Dashboard/CreateInvitation",
        props! {
            customer => &user.name,
            address => Hosts::current().url_of(SLUG_MARK),
            limit_reached => Invitation::limit_reached(&user).await?,
            themes => choices,
            occasion => start.occasion.as_deref().and_then(Occasion::named).unwrap_or_default(),
            theme => start.theme.filter(|theme| themes::exists(theme)).unwrap_or_else(|| themes::DEFAULT_THEME.to_string()),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NewInvitation>,
) -> laravel::Result<Redirect> {
    refuse_administrators(&user)?;

    let theme = form.theme.as_deref().unwrap_or(themes::DEFAULT_THEME);
    let occasion = form.occasion.unwrap_or_default();
    let draft = WeddingDraft::started(occasion, form.groom.as_deref(), form.bride.as_deref(), form.day);
    let invitation = open_at(&user, &form.slug, async {
        let mut invitation = Invitation::create_in(&user, &form.slug, theme, occasion).await?;
        if let Some(draft) = draft {
            invitation.save_draft(&draft).await?;
        }
        Ok(invitation)
    })
    .await?;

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

/// The tab an invitation opens on: the design while it is offline with its details unfinished, its guests once the wedding day
/// is over, otherwise its overview. Actions redirect to their own tab instead, so their notice isn't spent on a
/// redirect in between.
pub fn opening(invitation: &Invitation) -> Redirect {
    let unpublished = matches!(
        invitation.status,
        InvitationStatus::Draft | InvitationStatus::Unpublished
    );

    if unpublished && invitation.details_problem().is_some() {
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
    let revised = invitation.revised();
    let theme = revised.active_theme();

    Ok(inertia::render(
        "Dashboard/Builder",
        props! {
            customer => &user.name,
            invitation => InvitationSummary::of(&invitation),
            themes => themes::library(),
            look => invitation.look_in_draft(&theme, &allowance),
            active_theme => theme,
            guests_theme => invitation.active_theme(),
            waits_for_update => invitation.waits_for_update(),
            pending => invitation.pending_changes(),
            photo => revised.photo_version().map(|version| format!("/dashboard/invitations/{}/photo?v={version}", invitation.slug)),
            // What guests would hear, none when the package excludes music, or a piece that waits for an update.
            music => invitation.music_in_draft(&allowance),
            // What the package includes, or, before there is one, what each would.
            package => allowance.package(),
            packages => Package::on_sale().await?,
            wedding => invitation.wedding(),
            missing => draft.as_ref().map(|draft| draft.missing(invitation.occasion)),
            draft,
            // What the preview shows in place of a required field the draft leaves empty.
            placeholder => wedding::placeholder_for(invitation.occasion),
            can_change_occasion => invitation.can_change_occasion(),
        },
    ))
}

pub async fn destroy(invitation: Invitation, Valid(form): Valid<DeleteInvitation>) -> laravel::Result<Redirect> {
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

    Ok(redirect!(index))
}

/// The version of the card guests' links show, so the owner's browser keeps it until it changes.
fn card_version(invitation: &Invitation, allowance: &Allowance) -> laravel::Result<String> {
    let theme = invitation.active_theme();

    Ok(ShareCard::of(
        invitation.id,
        &theme,
        &invitation.wedding(),
        &invitation.look(&theme, allowance),
    )?
    .version)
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
