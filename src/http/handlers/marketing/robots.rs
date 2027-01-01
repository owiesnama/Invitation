use laravel::prelude::*;

use crate::support::hosts::Hosts;

/// What crawlers may read at the platform's host: the marketing pages, not calls to action, the dashboard, the account,
/// the administration or the sign-in pages, with the sitemap named.
pub async fn show() -> Response {
    let disallowed = [
        "/start",
        "/dashboard",
        "/account",
        "/admin",
        "/login",
        "/register",
        "/forgot-password",
        "/reset-password",
        "/verify-email",
    ];
    let rules: String = disallowed.iter().map(|path| format!("Disallow: {path}\n")).collect();

    format!(
        "User-agent: *\nAllow: /\n{rules}\nSitemap: {}/sitemap.xml\n",
        Hosts::current().platform_url()
    )
    .with_header("content-type", "text/plain; charset=utf-8")
    .with_header("cache-control", "public, max-age=3600")
}
