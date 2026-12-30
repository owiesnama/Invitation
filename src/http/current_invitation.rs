use laravel::axum::extract::FromRequestParts;
use laravel::axum::http::Method;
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
    // The host the router matched: a trusted proxy's forwarded host first, as the kernel has removed untrusted ones.
    // Read otherwise, a proxy forwarding the invitation's own domain beside a subdomain's `Host` would loop.
    let host = first_value(parts, "x-forwarded-host")
        .or_else(|| first_value(parts, "host"))
        .or_else(|| parts.uri.host())
        .unwrap_or_default();
    let hosts = Hosts::current();

    let Some(slug) = hosts.slug_for(host) else {
        return Err(not_found());
    };

    // One guests can't hear of answers as if it didn't exist, so its address reveals nothing about it. One with a
    // domain of its own is sent there from its subdomain, so its guests share one address, session and link preview.
    if let Some(invitation) = Invitation::find_by_slug(&slug)
        .await
        .map_err(IntoResponse::into_response)?
    {
        return match known_to_guests(&invitation) {
            true if hosts.is_address_of(host, &slug) => Ok(invitation),
            true => Err(send_on(parts, &hosts, &invitation)),
            false => Err(not_found()),
        };
    }

    match Invitation::renamed_from(&slug)
        .await
        .map_err(IntoResponse::into_response)?
    {
        Some(invitation) if known_to_guests(&invitation) => Err(send_on(parts, &hosts, &invitation)),
        _ => Err(not_found()),
    }
}

/// Sends a read on to the invitation's address. Only reads are sent on: a redirected form would arrive as a GET,
/// and its wish would be lost. The redirect is temporary because an owner may take an old subdomain back, and the
/// operator may take a domain out of `INVITATION_DOMAINS`.
fn send_on(parts: &Parts, hosts: &Hosts, invitation: &Invitation) -> Response {
    if !matches!(parts.method, Method::GET | Method::HEAD) {
        return not_found();
    }

    let path = parts.uri.path_and_query().map(|path| path.as_str()).unwrap_or("/");

    Redirect::to(format!("{}{path}", hosts.invitation_url(invitation))).into_response()
}

fn first_value<'a>(parts: &'a Parts, header: &str) -> Option<&'a str> {
    parts
        .headers
        .get(header)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(',').next())
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

fn known_to_guests(invitation: &Invitation) -> bool {
    invitation.is_public() || invitation.is_expired()
}

fn not_found() -> Response {
    laravel::abort(404).into_response()
}
