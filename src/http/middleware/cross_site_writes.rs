use laravel::http::{Next, Request, Response, middleware};

/// Refuse a write that the browser says another site started, before the session starts.
///
/// The browser leaves the `SameSite=Lax` session cookie off such a request, so the session middleware would start a
/// new, empty session, and the forgery check's 419 would carry its cookie back, signing the user out. Refusing here
/// sets no cookie at all. Requests without `Sec-Fetch-Site` (older browsers, plain HTTP, servers calling a webhook) go
/// on to the token check as before; same-site and same-origin requests, such as guests' wishes, are untouched.
#[middleware]
pub async fn reject_cross_site_writes(request: Request, next: Next) -> laravel::Result<Response> {
    let is_write = !matches!(request.method().as_str(), "GET" | "HEAD" | "OPTIONS");

    if is_write && request.header("sec-fetch-site") == Some("cross-site") {
        laravel::abort!(403);
    }

    Ok(next.run(request).await)
}
