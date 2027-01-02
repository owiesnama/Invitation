use laravel::http::StatusCode;
use laravel::prelude::*;

use crate::config::services::Paddle;
use crate::support::paddle::{self, Api};
use crate::support::payments::{self, Event};

/// Paddle's events. Each is a signed notice, not proof: what counts is read from Paddle's API before anything
/// changes. `200` only once the event is kept, so Paddle sends again whatever wasn't.
pub async fn store(request: Request) -> laravel::Result<StatusCode> {
    let config = laravel::config();
    let secret = config
        .section::<Paddle>()
        .webhook_secret
        .as_deref()
        .map(str::trim)
        .unwrap_or_default();
    if secret.is_empty() {
        return Ok(StatusCode::SERVICE_UNAVAILABLE);
    }

    let body = request.content().or_abort(400)?;
    let signature = request.header("paddle-signature").unwrap_or_default();
    if !paddle::signed(secret, signature, body.as_ref()) {
        tracing::warn!("A payment webhook of {} bytes wasn't signed by Paddle", body.len());

        return Ok(StatusCode::UNAUTHORIZED);
    }
    let Ok(event) = serde_json::from_slice::<Event>(body.as_ref()) else {
        tracing::warn!("A signed payment webhook of {} bytes couldn't be read", body.len());

        return Ok(StatusCode::BAD_REQUEST);
    };

    let received = match Api::configured() {
        Ok(api) => payments::receive(&api, &event).await?,
        Err(error) => Err(error),
    };

    Ok(match received {
        Ok(_) => StatusCode::OK,
        Err(error) => {
            tracing::warn!(
                "Paddle's `{}` {} waits for its next delivery: {error}",
                event.event_type,
                event.event_id
            );
            StatusCode::SERVICE_UNAVAILABLE
        }
    })
}
