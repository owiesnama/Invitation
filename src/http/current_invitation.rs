use laravel::axum::extract::FromRequestParts;
use laravel::axum::http::header::HOST;
use laravel::axum::http::request::Parts;

use crate::models::Invitation;
use crate::support::hosts::Hosts;

/// The invitation the request's host serves: its subdomain of the platform, or a domain of its own.
pub struct CurrentInvitation(pub Invitation);

impl<S: Send + Sync> FromRequestParts<S> for CurrentInvitation {
    type Rejection = laravel::Error;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let host = parts
            .headers
            .get(HOST)
            .and_then(|host| host.to_str().ok())
            .or_else(|| parts.uri.host())
            .unwrap_or_default();

        let Some(slug) = Hosts::current().slug_for(host) else {
            return Err(laravel::abort(404));
        };

        match Invitation::find_by_slug(&slug).await? {
            Some(invitation) => Ok(Self(invitation)),
            None => Err(laravel::abort(404)),
        }
    }
}
