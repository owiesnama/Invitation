use laravel::axum::extract::FromRequestParts;
use laravel::axum::http::Method;
use laravel::axum::http::header::HOST;
use laravel::axum::http::request::Parts;
use laravel::http::{IntoResponse, Response};
use laravel::prelude::Redirect;

use crate::models::Invitation;
use crate::support::hosts::Hosts;

/// The invitation the request's host serves, at its subdomain of the platform or a domain of its own, while guests
/// may open it. At a subdomain it had before, guests' links are sent on to the one it has now.
pub struct CurrentInvitation(pub Invitation);

impl<S: Send + Sync> FromRequestParts<S> for CurrentInvitation {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let host = parts
            .headers
            .get(HOST)
            .and_then(|host| host.to_str().ok())
            .or_else(|| parts.uri.host())
            .unwrap_or_default();
        let hosts = Hosts::current();

        let Some(slug) = hosts.slug_for(host) else {
            return Err(not_found());
        };

        // One that isn't public answers as if it didn't exist, so its address reveals nothing about it.
        if let Some(invitation) = Invitation::find_by_slug(&slug)
            .await
            .map_err(IntoResponse::into_response)?
        {
            return match invitation.is_public() {
                true => Ok(Self(invitation)),
                false => Err(not_found()),
            };
        }

        // Only reads are sent on: a redirected form would arrive as a GET, and its wish would be lost. The redirect is
        // temporary because the owner may take the old subdomain back.
        match Invitation::renamed_from(&slug)
            .await
            .map_err(IntoResponse::into_response)?
        {
            Some(invitation) if invitation.is_public() && matches!(parts.method, Method::GET | Method::HEAD) => {
                let path = parts.uri.path_and_query().map(|path| path.as_str()).unwrap_or("/");

                Err(Redirect::to(format!("{}{path}", hosts.invitation_url(&invitation))).into_response())
            }
            _ => Err(not_found()),
        }
    }
}

fn not_found() -> Response {
    laravel::abort(404).into_response()
}
