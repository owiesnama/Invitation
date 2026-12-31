use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;

use crate::models::{Invitation, User};

/// Sends the owner's bookmarks to an invitation's dashboard at a subdomain it had before to the same page at its
/// current one. Anyone else's request goes on to the 404 an unknown subdomain gets, so it tells nobody that the
/// subdomain was ever used.
#[middleware]
pub async fn follow_renamed_invitations(request: Request, next: Next) -> laravel::Result<Response> {
    if matches!(request.method().as_str(), "GET" | "HEAD")
        && let Some(to) = current_address(&request).await?
    {
        return Ok(Redirect::to(to).into_response());
    }

    Ok(next.run(request).await)
}

async fn current_address(request: &Request) -> laravel::Result<Option<String>> {
    let Some(slug) = request.route("invitation") else {
        return Ok(None);
    };
    if Invitation::find_by_slug(slug).await?.is_some() {
        return Ok(None);
    }
    let (Some(invitation), Some(user)) = (Invitation::renamed_from(slug).await?, request.user::<User>().await?) else {
        return Ok(None);
    };
    if invitation.user_id != user.id {
        return Ok(None);
    }

    let old = format!("/dashboard/invitations/{slug}");
    let Some(rest) = request.path().strip_prefix(&old) else {
        return Ok(None);
    };
    let query = request
        .full_url()
        .split_once('?')
        .map(|(_, query)| format!("?{query}"))
        .unwrap_or_default();

    Ok(Some(format!("/dashboard/invitations/{}{rest}{query}", invitation.slug)))
}
