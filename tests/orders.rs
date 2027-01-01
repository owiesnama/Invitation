use app::models::{
    Entitlement, EntitlementEnd, EntitlementSource, Invitation, Order, OrderStatus, Package, PaymentEvent,
    PaymentEventOutcome, User,
};
use app::testing::dashboard;
use laravel::db;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

async fn package(slug: &str) -> laravel::Result<Package> {
    Ok(Package::find_by_slug(slug).await?.expect("the package exists"))
}

async fn reload(order: &Order) -> laravel::Result<Order> {
    Order::find_or_fail(order.id).await
}

/// A paid order that activated the invitation's package.
async fn paid_order(invitation: &Invitation) -> laravel::Result<(Order, Entitlement)> {
    let active = Entitlement::active_for(invitation).await?.expect("a package");
    let (id, activated) = (active.id, laravel::now());
    let order = Order::factory()
        .for_invitation(invitation)
        .status(OrderStatus::Paid)
        .state(move |order, _| order.entitlement_id(Some(id)).activated_at(Some(activated.clone())))
        .create()
        .await?;

    Ok((order, active))
}

#[laravel::test]
async fn statuses_only_move_forward(_app: Application) -> laravel::Result<()> {
    let at = |seconds: i64| Timestamp::from_second(1_800_000_000 + seconds).unwrap();
    let mut orders = Vec::new();
    for status in [
        OrderStatus::Pending,
        OrderStatus::Failed,
        OrderStatus::Cancelled,
        OrderStatus::Paid,
        OrderStatus::Refunded,
    ] {
        let order = Order::factory()
            .status(status)
            .state(move |order, _| order.status_at(at(0)))
            .create()
            .await?;
        orders.push(order);
    }
    let order = |status: OrderStatus| orders.iter().find(|order| order.status == status).expect("one of each");
    use OrderStatus::*;

    // Up the ranks, whenever it happened: money taken after a cancellation still counts, and a refund is final.
    for (from, to) in [
        (Pending, Cancelled),
        (Pending, Paid),
        (Failed, Paid),
        (Cancelled, Paid),
        (Paid, Refunded),
    ] {
        assert!(order(from).may_become(to, at(-60)), "{from:?} to {to:?}");
    }
    // Never down, nor to where it is.
    for (from, to) in [
        (Paid, Failed),
        (Paid, Pending),
        (Paid, Cancelled),
        (Paid, Paid),
        (Cancelled, Pending),
        (Refunded, Paid),
        (Refunded, Refunded),
        (Pending, Pending),
    ] {
        assert!(!order(from).may_become(to, at(60)), "{from:?} to {to:?}");
    }
    // Between the open ones, only what happened later: a retry after a failure, not an old failure after it.
    assert!(order(Failed).may_become(Pending, at(1)));
    assert!(order(Pending).may_become(Failed, at(1)));
    assert!(!order(Pending).may_become(Failed, at(0)));
    assert!(!order(Failed).may_become(Pending, at(-1)));

    assert!(Pending.is_open() && Failed.is_open());
    assert!(!Cancelled.is_open() && !Paid.is_open() && !Refunded.is_open());

    Ok(())
}

#[laravel::test]
async fn an_invitation_has_one_open_order_at_most(_app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    Order::factory().for_invitation(&invitation).create().await?;

    let second = Order::factory()
        .for_invitation(&invitation)
        .status(OrderStatus::Failed)
        .create()
        .await;
    assert!(
        second.is_err_and(|error| db::is_unique_violation(&error)),
        "a second open order"
    );

    // Closed ones don't count, and neither do other invitations'.
    for status in [OrderStatus::Cancelled, OrderStatus::Paid, OrderStatus::Refunded] {
        Order::factory()
            .for_invitation(&invitation)
            .status(status)
            .create()
            .await?;
    }
    let other = Invitation::factory().create().await?;
    Order::factory().for_invitation(&other).create().await?;

    Ok(())
}

#[laravel::test]
async fn a_paddle_transaction_and_an_event_are_recorded_once(_app: Application) -> laravel::Result<()> {
    let order = Order::factory()
        .state(|order, _| order.paddle_transaction_id(Some("txn_test_1".to_string())))
        .create()
        .await?;
    let again = Order::factory()
        .status(OrderStatus::Cancelled)
        .state(|order, _| order.paddle_transaction_id(Some("txn_test_1".to_string())))
        .create()
        .await;
    assert!(again.is_err_and(|error| db::is_unique_violation(&error)));

    let event = || {
        create!(PaymentEvent {
            paddle_event_id: "evt_test_1",
            event_type: "transaction.paid",
            occurred_at: laravel::now(),
            order_id: Some(order.id),
            outcome: PaymentEventOutcome::Applied,
        })
    };
    event().await?;
    assert!(event().await.is_err_and(|error| db::is_unique_violation(&error)));

    Ok(())
}

#[laravel::test]
async fn deleting_a_paid_invitation_keeps_its_orders_without_it(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let invitation = Invitation::factory()
        .for_(Invitation::user, &owner)
        .with_package("basic")
        .create()
        .await?;
    let (paid, _) = paid_order(&invitation).await?;
    let open = Order::factory().for_invitation(&invitation).create().await?;

    app.delete(dashboard(&invitation, ""))
        .acting_as(&owner)
        .form([("slug", invitation.slug.as_str())])
        .await
        .assert_redirect_to("/dashboard");

    assert!(Invitation::find(invitation.id).await?.is_none());
    let paid = reload(&paid).await?;
    assert_eq!(paid.invitation_id, None);
    assert_eq!(paid.entitlement_id, None, "its entitlement went with the invitation");
    assert!(paid.activated_at.is_some(), "when it was activated stays");
    assert_eq!(paid.status, OrderStatus::Paid);
    assert_eq!(paid.user_id, Some(owner.id), "the account still has its purchase");
    assert!(paid.invitation_address.contains(&invitation.slug));

    let open = reload(&open).await?;
    assert_eq!(open.status, OrderStatus::Cancelled, "nothing is left to pay for");
    assert_eq!(open.invitation_id, None);

    Ok(())
}

#[laravel::test]
async fn deleting_an_account_keeps_its_orders_without_it(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let invitation = Invitation::factory()
        .for_(Invitation::user, &owner)
        .with_package("basic")
        .create()
        .await?;
    let (paid, _) = paid_order(&invitation).await?;
    let someone = User::factory().create().await?;
    let theirs = Invitation::factory().for_(Invitation::user, &someone).create().await?;
    let their_open = Order::factory().for_invitation(&theirs).create().await?;

    app.delete("/account")
        .acting_as(&owner)
        .form([("password", "password"), ("email", owner.email.as_str())])
        .await
        .assert_redirect();

    assert!(User::find(owner.id).await?.is_none());
    let paid = reload(&paid).await?;
    assert_eq!(
        (paid.user_id, paid.invitation_id, paid.entitlement_id),
        (None, None, None)
    );
    assert_eq!(paid.status, OrderStatus::Paid);
    assert_eq!(paid.due, 9_900, "the purchase is still on record");

    let their_open = reload(&their_open).await?;
    assert_eq!(
        their_open.status,
        OrderStatus::Pending,
        "another account's order is untouched"
    );
    assert_eq!(their_open.user_id, Some(someone.id));

    Ok(())
}

#[laravel::test]
async fn an_upgrade_order_outlives_the_entitlement_it_replaces(_app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().with_package("basic").create().await?;
    let basic = Entitlement::active_for(&invitation).await?.expect("a package");
    let id = basic.id;
    let order = Order::factory()
        .for_invitation(&invitation)
        .state(move |order, _| {
            order
                .replaces_id(Some(id))
                .replaces_reason(Some(EntitlementEnd::Upgraded))
        })
        .create()
        .await?;

    Invitation::delete_rows(&[invitation.id]).await?;

    let order = reload(&order).await?;
    assert_eq!(order.replaces_id, None);
    assert_eq!(order.replaces_reason, Some(EntitlementEnd::Upgraded));

    Ok(())
}

/// An order activates what it bought, from its own copy of the package: the package edited after the order changes
/// neither what is due nor what the invitation gets.
#[laravel::test]
async fn an_order_activates_from_its_own_snapshot(_app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;
    let mut invitation = Invitation::find_or_fail(invitation.id).await?;
    let mut standard = package("standard").await?;
    let ordered = standard.snapshot();
    let quote = Entitlement::quote(&invitation, &ordered)
        .await?
        .expect("a first purchase");

    let mut limits = standard.limits.clone();
    limits.days = Some(30);
    update!(standard {
        price: 25_000u64,
        limits,
    })
    .await?;

    let granted = Entitlement::grant_as_quoted(
        &mut invitation,
        standard.id,
        &ordered,
        quote.due,
        EntitlementSource::Order,
        "Order 1, Paddle txn_test",
        &quote,
    )
    .await?
    .expect("granted as ordered");

    assert_eq!(quote.due, 19_900);
    assert_eq!(granted.source, EntitlementSource::Order);
    assert_eq!(granted.package(), ordered);
    assert_eq!(granted.paid, 19_900);

    // It reads back as an order's, with the period it was ordered with.
    let read = Entitlement::active_for(&invitation).await?.expect("active");
    assert_eq!(read.source, EntitlementSource::Order);
    let invitation = Invitation::find_or_fail(invitation.id).await?;
    assert_eq!(invitation.expires_at, Entitlement::end_of(read.started_at, Some(180)));

    Ok(())
}

/// A refund ends the package its payment bought, and never one that replaced it since.
#[laravel::test]
async fn ending_by_id_ends_only_that_entitlement_while_it_is_active(_app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().with_package("basic").create().await?;
    let mut invitation = Invitation::find_or_fail(invitation.id).await?;
    let basic = Entitlement::active_for(&invitation).await?.expect("a package");
    Entitlement::grant(
        &mut invitation,
        &package("premium").await?,
        25_000,
        "Upgraded by a test",
    )
    .await?
    .expect("an upgrade");
    let premium = Entitlement::active_for(&invitation).await?.expect("a package");

    assert!(!Entitlement::end_by_id(&mut invitation, basic.id, EntitlementEnd::Refunded, "Basic refunded").await?);
    let still = Entitlement::active_for(&invitation).await?.expect("Premium stays");
    assert_eq!(still.id, premium.id);
    assert_eq!(still.ended_at, None);

    assert!(
        Entitlement::end_by_id(
            &mut invitation,
            premium.id,
            EntitlementEnd::Refunded,
            "Premium refunded"
        )
        .await?
    );
    assert!(Entitlement::active_for(&invitation).await?.is_none());
    let ended = Entitlement::find_or_fail(premium.id).await?;
    assert_eq!(ended.end_reason, Some(EntitlementEnd::Refunded));
    assert_eq!(invitation.status, app::models::InvitationStatus::Unpublished);

    Ok(())
}

/// What Paddle is asked to charge: in US dollars at the peg until SAR is found to be charged, for each package and
/// each upgrade's difference, and stated beside the SAR price.
#[test]
fn packages_are_charged_in_dollars_at_the_peg() {
    use app::http::Lang;
    use app::support::money::{self, Charge};

    let cents = |halalas| money::charged_in(halalas, Charge::Usd).amount;
    // Basic, Standard, Premium; Basic to Standard, Basic to Premium, Standard to Premium.
    assert_eq!(
        [9_900, 19_900, 34_900, 10_000, 25_000, 15_000].map(cents),
        [2_640, 5_307, 9_307, 2_667, 6_667, 4_000]
    );
    assert_eq!(money::charged(9_900).currency.code(), "USD");
    assert_eq!(money::charged_in(9_900, Charge::Sar).amount, 9_900);

    assert_eq!(
        money::fee_in(9_900, Charge::Usd, Lang::Ar),
        "99 ر.س، تُدفع 26.40 دولاراً أمريكياً عبر Paddle"
    );
    assert_eq!(
        money::fee_in(15_000, Charge::Usd, Lang::En),
        "150 SAR, paid as 40.00 USD through Paddle"
    );
    assert_eq!(money::fee_in(9_950, Charge::Sar, Lang::En), "99.50 SAR");
}
