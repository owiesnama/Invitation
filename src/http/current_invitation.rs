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
        match at_host(parts).await? {
            invitation if invitation.is_public() => Ok(Self(invitation)),
            _ => Err(not_found()),
        }
    }
}

/// What guests find at the invitation's address: the invitation while they may open it, or, once its lifetime is
/// over, a page saying it has ended. Only the invitation's page takes this; everything else it served stays gone.
pub enum InvitationVisit {
    Open(Invitation),
    Closed(Invitation),
}

impl<S: Send + Sync> FromRequestParts<S> for InvitationVisit {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let invitation = at_host(parts).await?;

        Ok(match invitation.is_public() {
            true => Self::Open(invitation),
            false => Self::Closed(invitation),
        })
    }
}

/// The invitation at the request's host, if it is public or has ended, which are the ones guests may hear of.
async fn at_host(parts: &Parts) -> Result<Invitation, Response> {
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

    // One guests can't hear of answers as if it didn't exist, so its address reveals nothing about it.
    if let Some(invitation) = Invitation::find_by_slug(&slug)
        .await
        .map_err(IntoResponse::into_response)?
    {
        return match known_to_guests(&invitation) {
            true => Ok(invitation),
            false => Err(not_found()),
        };
    }

    // Only reads are sent on: a redirected form would arrive as a GET, and its wish would be lost. The redirect is
    // temporary because the owner may take the old subdomain back.
    match Invitation::renamed_from(&slug)
        .await
        .map_err(IntoResponse::into_response)?
    {
        Some(invitation) if known_to_guests(&invitation) && matches!(parts.method, Method::GET | Method::HEAD) => {
            let path = parts.uri.path_and_query().map(|path| path.as_str()).unwrap_or("/");

            Err(Redirect::to(format!("{}{path}", hosts.invitation_url(&invitation))).into_response())
        }
        _ => Err(not_found()),
    }
}

fn known_to_guests(invitation: &Invitation) -> bool {
    invitation.is_public() || invitation.is_expired()
}

fn not_found() -> Response {
    laravel::abort(404).into_response()
}
