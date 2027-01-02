use laravel::prelude::*;

use crate::http::handlers::dashboard::{self, orders};
use crate::models::{Invitation, User};
use crate::support::paddle::Api;

/// The browser says the checkout completed, which proves nothing: the transaction is read from Paddle's API and
/// applied as the webhook applies it, whichever comes first.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    invitation: Invitation,
    Params((_, id)): Params<(String, u64)>,
) -> laravel::Result<Redirect> {
    dashboard::authorize(&user, &invitation).await?;
    let mut order = orders::find(&invitation, id).await?;

    if let (Ok(api), Some(transaction)) = (Api::configured(), order.paddle_transaction_id.clone()) {
        match api.transaction(&transaction).await {
            Ok(read) if read.order_id() == Some(order.id) => {
                order.apply(&read, false, laravel::now().timestamp()).await?;
            }
            Ok(_) => tracing::warn!("Paddle's {transaction} doesn't name order {}", order.id),
            Err(error) => tracing::warn!("Order {} couldn't be confirmed with Paddle: {error}", order.id),
        }
    }

    Ok(Redirect::to(orders::path(&invitation, &order)))
}
