use laravel::http::{Next, Request, Response, middleware};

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
        // `Origin: null`, from sandboxed frames and redirected posts, names no host and so is never ours.
        None => request.header("origin").is_some_and(|origin| {
            let host = origin.split_once("://").map_or("", |(_, rest)| rest);
            let ours = request.header("host").unwrap_or_default();

            host.is_empty() || !Hosts::current().same_site(host, ours)
        }),
    }
}
