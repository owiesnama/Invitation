use laravel::http::{Next, Request, Response, middleware};

use url::Url;

use crate::support::hosts::Hosts;

/// Refuse a write that another site started, before the session starts.
///
/// The browser leaves the `SameSite=Lax` session cookie off such a request, so the session middleware would start a
/// new, empty session, and the forgery check's 419 would carry its cookie back, signing the user out. Refusing here
/// sets no cookie at all. Browsers say where a request comes from with `Sec-Fetch-Site`; those that don't (Safari
/// before 16.4, any browser over plain HTTP) still send `Origin` on a form post. A write with neither, such as one
/// from a script on a server, goes on to the token check as before.
#[middleware]
pub async fn reject_cross_site_writes(request: Request, next: Next) -> laravel::Result<Response> {
    let is_write = !matches!(request.method().as_str(), "GET" | "HEAD" | "OPTIONS");

    if is_write && from_another_site(&request) {
        laravel::abort!(403);
    }

    Ok(next.run(request).await)
}

fn from_another_site(request: &Request) -> bool {
    match request.header("sec-fetch-site").filter(|site| !site.is_empty()) {
        Some(site) => site == "cross-site",
        None => request
            .header("origin")
            .is_some_and(|origin| !same_site(origin, &request.origin())),
    }
}

/// Whether a request from `origin` to `ours` is same-site as browsers count it, scheme included: `http://` and
/// `https://` pages of one domain are different sites. `Origin: null`, from sandboxed frames and redirected posts, names
/// no site and so is never ours.
fn same_site(origin: &str, ours: &str) -> bool {
    let (Ok(origin), Ok(ours)) = (Url::parse(origin), Url::parse(ours)) else {
        return false;
    };

    match (origin.host_str(), ours.host_str()) {
        (Some(theirs), Some(ours_host)) => {
            origin.scheme() == ours.scheme() && Hosts::current().same_site(theirs, ours_host)
        }
        _ => false,
    }
}
