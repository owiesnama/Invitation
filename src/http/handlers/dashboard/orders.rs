use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::config::services::Paddle;
use crate::http::Lang;
use crate::http::handlers::dashboard::{self, InvitationSummary, packages};
use crate::models::{
    Entitlement, EntitlementEnd, EntitlementSource, Invitation, InvitationPolicy, InvitationStatus, Order, OrderStatus,
    Package, PaddlePrice, Snapshot, User,
};
use crate::support::hosts::Hosts;
use crate::support::money::{self, Unit};
use crate::support::paddle::{Api, Sold};
use crate::support::{checkout, themes};

#[laravel::input]
#[validate(authorize(InvitationPolicy::update, route("invitation")))]
pub struct NewOrder {
    /// The slug of a package on sale.
    #[validate(required)]
    pub package: String,
    /// That the invitation's design isn't among the package's, and another will be chosen.
    #[serde(default)]
    pub acknowledged: bool,
}

/// Starts paying for a package: quotes it, replaces any order still open, and creates Paddle's transaction at what
/// is due. Only the server sets the item and the amount.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    invitation: Invitation,
    Valid(form): Valid<NewOrder>,
) -> laravel::Result<Redirect> {
    if !checkout::is_open_for(&user) {
        laravel::abort!(403);
    }
    let Some(package) = Package::sold()
        .await?
        .into_iter()
        .find(|package| package.slug == form.package)
    else {
        invalid!(package => "unknown");
    };
    let snapshot = package.snapshot();
    // `quote` would offer a complimentary invitation a new period once its end passed.
    let active = Entitlement::active_for(&invitation).await?;
    if active.is_some_and(|active| active.source == EntitlementSource::Complimentary) {
        invalid!(package => "complimentary");
    }
    let Ok(quote) = Entitlement::quote(&invitation, &snapshot).await? else {
        invalid!(package => "not_an_upgrade");
    };
    let replaces = quote.replaces.as_ref().map(|(replaced, reason)| (replaced.id, *reason));
    // Buying again after a lapse unpublishes it, which guests at a domain the configuration names don't expect.
    let lapsed = matches!(replaces, Some((_, EntitlementEnd::Lapsed)));
    if lapsed && invitation.status == InvitationStatus::Published && Hosts::current().is_kept(&invitation.slug) {
        invalid!(package => "kept");
    }
    if !snapshot.limits.allows_theme(&invitation.theme) && !form.acknowledged {
        invalid!(package => "design");
    }

    let api = Api::configured().ok();
    if let Some(mut open) = Order::open_for(&invitation).await? {
        cancel(api.as_ref(), &mut open).await?;
    }
    let upgrade = matches!(replaces, Some((_, EntitlementEnd::Upgraded)));
    let mut order = create!(Order {
        user_id: Some(user.id),
        invitation_id: Some(invitation.id),
        invitation_address: Hosts::current().invitation_url(&invitation),
        package_id: package.id,
        days: snapshot.limits.days,
        snapshot,
        due: quote.due,
        replaces_id: replaces.map(|(id, _)| id),
        replaces_reason: replaces.map(|(_, reason)| reason),
        starts_at: upgrade.then_some(quote.starts),
        charged_amount: quote.due,
        charged_currency: Unit::Usd.code(),
        status: OrderStatus::Pending,
        status_at: laravel::now(),
        refunded_charged: 0u64,
    })
    .await?;

    if let Err(reason) = begin(api.as_ref(), &mut order).await? {
        tracing::warn!("Order {} couldn't start with Paddle: {reason}", order.id);
        order.cancel().await?;
        invalid!(package => "unavailable");
    }

    Ok(Redirect::to(path(&invitation, &order)))
}

/// Creates the order's transaction with Paddle and keeps its id, or says why it couldn't.
async fn begin(api: Option<&Api>, order: &mut Order) -> laravel::Result<Result<(), String>> {
    let Some(api) = api else {
        return Ok(Err("Paddle isn't configured".into()));
    };
    let Some(sold) = PaddlePrice::sold_for(api.environment(), order).await? else {
        return Ok(Err(
            "its package has no product in Paddle's catalog; run paddle:catalog --apply".into(),
        ));
    };
    let transaction = match api.create_transaction(order, &sold).await {
        Ok(transaction) => transaction,
        Err(error) => return Ok(Err(error.to_string())),
    };
    let price = match sold {
        Sold::Catalog { price_id } => Some(price_id),
        Sold::OneOff { .. } => None,
    };
    update!(order {
        paddle_transaction_id: Some(transaction.id),
        paddle_price_id: price,
    })
    .await?;

    Ok(Ok(()))
}

/// Cancels an open order, and its transaction with Paddle as far as Paddle lets it: one that stays payable there is
/// still applied if it is paid, and listed.
pub async fn cancel(api: Option<&Api>, order: &mut Order) -> laravel::Result<()> {
    if let (Some(api), Some(transaction)) = (api, order.paddle_transaction_id.as_deref())
        && let Err(error) = api.cancel_transaction(transaction).await
    {
        tracing::warn!("Paddle didn't cancel {transaction} of order {}: {error}", order.id);
    }
    order.cancel().await?;

    Ok(())
}

pub fn path(invitation: &Invitation, order: &Order) -> String {
    format!("/dashboard/invitations/{}/orders/{}", invitation.slug, order.id)
}

/// The invitation's order `id`, or 404: never another invitation's.
pub async fn find(invitation: &Invitation, id: u64) -> laravel::Result<Order> {
    let order = Order::find(id).await?;

    order
        .filter(|order| order.invitation_id == Some(invitation.id))
        .or_abort(404)
}

/// An order as its page shows it.
#[derive(Serialize)]
struct Shown<'a> {
    id: u64,
    status: OrderStatus,
    /// Paid, and the package is the invitation's.
    activated: bool,
    /// Paid, and waiting for the operator.
    under_review: bool,
    package: &'a Snapshot,
    themes_included: usize,
    due_shown: String,
    /// What Paddle charges, in dollars alone.
    charged_shown: String,
    upgrade: bool,
    days: Option<u32>,
    /// Whether the invitation's design isn't among the package's.
    excludes_design: Option<String>,
    transaction: Option<&'a str>,
}

/// What the page opens Paddle's checkout with: never the API key.
#[derive(Serialize)]
pub struct Checkout {
    environment: &'static str,
    client_token: String,
}

impl Checkout {
    pub fn current() -> Option<Self> {
        let config = laravel::config();
        let settings = config.section::<Paddle>();
        let api = Api::new(settings).ok()?;
        let client_token = settings
            .client_token
            .as_deref()
            .map(str::trim)
            .filter(|token| !token.is_empty())?;

        Some(Self {
            environment: api.environment().name(),
            client_token: client_token.to_owned(),
        })
    }
}

/// The order's page: what is bought and for how much before paying, then what became of the payment.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    invitation: Invitation,
    Params((_, id)): Params<(String, u64)>,
) -> laravel::Result<Page> {
    dashboard::authorize(&user, &invitation).await?;
    let order = find(&invitation, id).await?;
    let limits = &order.snapshot.limits;
    let excluded = (!limits.allows_theme(&invitation.theme)).then(|| themes::find_or_default(&invitation.theme));

    Ok(inertia::render(
        "Dashboard/Order",
        props! {
            customer => &user.name,
            email => &user.email,
            invitation => InvitationSummary::of(&invitation),
            order => Shown {
                id: order.id,
                status: order.status,
                activated: order.activated_at.is_some(),
                under_review: order.status == OrderStatus::Paid && order.activated_at.is_none(),
                package: &order.snapshot,
                themes_included: limits.themes_included(),
                due_shown: money::price(order.due, money::shown_to(&user).await?, Lang::Ar),
                charged_shown: money::price(order.charged_amount, None, Lang::Ar),
                upgrade: order.replaces_reason == Some(EntitlementEnd::Upgraded),
                days: order.days,
                excludes_design: excluded.map(|theme| theme.name.ar.clone()),
                transaction: order.paddle_transaction_id.as_deref(),
            },
            checkout => checkout::is_open_for(&user).then(Checkout::current).flatten(),
        },
    ))
}

/// Cancels an order that wasn't paid.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    invitation: Invitation,
    Params((_, id)): Params<(String, u64)>,
) -> laravel::Result<Redirect> {
    dashboard::authorize(&user, &invitation).await?;
    let mut order = find(&invitation, id).await?;

    if order.status.is_open() {
        cancel(Api::configured().ok().as_ref(), &mut order).await?;
        inertia::flash("order", "cancelled")?;
    }

    Ok(redirect!(packages::show, &invitation))
}
