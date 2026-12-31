use laravel::http::{Next, Request, Response, StatusCode, middleware};

use crate::http::cache;

/// Keep no response but the file itself in any cache.
///
/// A file's handler picks its cache before the file is opened, so a missing or unreadable one would carry it onto
/// the error page, and the photo's and card's year with it. An answer on these routes that is no file at all, such
/// as a 404 or the redirect from a subdomain the invitation had before, carries none either, and ends in `.jpg`,
/// which a CDN may keep by its extension alone.
#[middleware]
pub async fn cache_only_files(request: Request, next: Next) -> Response {
    let response = next.run(request).await;

    if matches!(response.status(), StatusCode::OK | StatusCode::PARTIAL_CONTENT) {
        return response;
    }

    response.with_header("cache-control", cache::NO_STORE)
}
