use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::http::handlers::dashboard::orders::{self, Checkout};
use crate::models::{Invitation, Order, User};

#[laravel::query]
pub struct Paying {
    /// The transaction Paddle's own link names.
    pub _ptxn: Option<String>,
}

/// Paddle's default payment link, which its emails and each transaction's own address lead to: the order's page for
/// the signed-in account it belongs to, otherwise a bare page where Paddle.js opens the transaction the link names.
pub async fn show(user: Option<Authenticated<User>>, Query(paying): Query<Paying>) -> laravel::Result<Response> {
    let checkout = Checkout::current().or_abort(404)?;

    if let (Some(Authenticated(user)), Some(transaction)) = (user, paying._ptxn.as_deref()) {
        let order = Order::query()
            .filter(Order::paddle_transaction_id.eq(transaction))
            .filter(Order::user_id.eq(user.id))
            .first()
            .await?;
        if let Some(order) = order
            && let Some(id) = order.invitation_id
            && let Some(invitation) = Invitation::find(id).await?
        {
            return Ok(Redirect::to(orders::path(&invitation, &order)).into_response());
        }
    }

    Ok(inertia::render("Pay", props! { checkout => checkout }).into_response())
}
