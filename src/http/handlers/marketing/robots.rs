use laravel::prelude::*;

use crate::support::hosts::Hosts;

/// What crawlers may read at the platform's host: the marketing pages, not calls to action, the dashboard, the account
/// or the administration, with the sitemap named. The sign-in pages are left open: they are served `noindex`, which a
/// crawler kept out by `Disallow` would never read, so it could still list their addresses.
pub async fn show() -> Response {
    let disallowed = ["/start", "/dashboard", "/account", "/admin"];
    let rules: String = disallowed.iter().map(|path| format!("Disallow: {path}\n")).collect();

    format!(
        "User-agent: *\nAllow: /\n{rules}\nSitemap: {}/sitemap.xml\n",
        Hosts::current().platform_url()
    )
    .with_header("content-type", "text/plain; charset=utf-8")
    .with_header("cache-control", "public, max-age=3600")
}
