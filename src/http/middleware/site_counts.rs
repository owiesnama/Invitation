use laravel::http::{Next, Request, Response, StatusCode, middleware};

use crate::http::Lang;
use crate::models::{SiteCount, SiteEvent, is_robot};
use crate::support::hosts::Hosts;

/// Count a marketing page served, once its handler has answered it: on a full load or an Inertia visit, not on a
/// partial reload, a prefetch, a robot's fetch or a demo drawn inside the landing page, and not for a redirect or an
/// error.
#[middleware]
pub async fn count_views(request: Request, next: Next) -> Response {
    let view = (is_visit(&request) && !is_framed(&request))
        .then(|| (page_of(request.path()), Lang::of_path(request.path()), source(&request)));
    let response = next.run(request).await;

    if let Some((page, lang, source)) = view
        && response.status() == StatusCode::OK
    {
        SiteCount::record(SiteEvent::View, &page, Some(lang), &source).await;
    }

    response
}

/// Whether a request is a person's visit to count: a page asked for in full by a browser that isn't a robot.
pub fn is_visit(request: &Request) -> bool {
    let partial = [
        "x-inertia-partial-component",
        "x-inertia-partial-data",
        "x-inertia-partial-except",
    ]
    .into_iter()
    .any(|header| request.header(header).is_some());

    request.method().as_str() == "GET" && !partial && !request.prefetch() && !is_robot(request.header("user-agent"))
}

/// Whether it is the demo in the landing page's phone (`marketing::templates::framed_url`), which that page's own view
/// counts.
fn is_framed(request: &Request) -> bool {
    request
        .uri()
        .query()
        .is_some_and(|query| url::form_urlencoded::parse(query.as_bytes()).any(|(name, _)| name == "frame"))
}

/// Where the visitor came from, by `SiteCount::source_of`'s rule.
pub fn source(request: &Request) -> String {
    let utm_source = request.uri().query().and_then(|query| {
        url::form_urlencoded::parse(query.as_bytes())
            .find(|(name, _)| name == "utm_source")
            .map(|(_, value)| value.into_owned())
    });

    SiteCount::source_of(utm_source.as_deref(), request.header("referer"), &Hosts::current())
}

/// The page's Arabic address, as `Lang::path` takes it: `/en/pricing` is `/pricing`, and a trailing slash, which the
/// router ignores, is left out.
fn page_of(path: &str) -> String {
    let page = match Lang::of_path(path) {
        Lang::Ar => path,
        Lang::En => &path["/en".len()..],
    };
    let page = page.trim_end_matches('/');

    if page.is_empty() {
        "/".to_string()
    } else {
        page.to_string()
    }
}
