use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::{LimitUploads, PreventRequestForgery, Throttle};
use laravel::prelude::*;
use laravel::session::StartSession;

use crate::http::handlers::{
    account, admin, dashboard, email_verification, email_verification_link, invitation, marketing,
    password_reset_links, password_resets, pay, photo, registrations, rsvps, sessions, share_card, wish_media, wishes,
};
use crate::http::middleware::{cache_only_files, count_views, follow_renamed_invitations};
use crate::support::hosts::Hosts;

pub fn routes(route: &mut Router, hosts: &Hosts, registration_open: bool) {
    route
        .domain(&hosts.platform)
        .group(|route| platform(route, hosts, registration_open));

    // An invitation with a domain of its own answers there too, and sends its couple's old admin links on...
    for (domain, _) in &hosts.own_domains {
        route.domain(domain).group(|route| {
            invitation_routes(route);
            route.redirect("/admin", &format!("{}/dashboard", hosts.platform_url()));
            route.redirect("/admin/login", &format!("{}/login", hosts.platform_url()));
        });
    }

    // `www` is kept from invitations, so it only ever names the platform. Its redirects start no session, so a crawler
    // following one gets no cookie.
    route
        .domain(&format!("www.{}", hosts.platform))
        .without_middleware::<StartSession>()
        .without_middleware::<PreventRequestForgery>()
        .group(|route| {
            route.permanent_redirect("/", &hosts.platform_url());
            route.permanent_redirect("/{*path}", &format!("{}/{{*path}}", hosts.platform_url()));
        });

    route
        .domain(&format!("{{invitation}}.{}", hosts.platform))
        .group(invitation_routes);

    route.fallback(async || laravel::abort(404));
}

/// What guests see, at each invitation's host.
fn invitation_routes(route: &mut Router) {
    route.get("/", invitation::show);
    // Kept for a year, so they carry no cookie, which a shared cache would keep and hand on with them.
    route
        .without_middleware::<StartSession>()
        .without_middleware::<PreventRequestForgery>()
        .middleware(cache_only_files)
        .group(|route| {
            route.get("/og-card.jpg", share_card::show);
            route.get("/photo.jpg", photo::show);
        });
    route
        .middleware(LimitUploads::megabytes(wishes::UPLOAD_LIMIT_MEGABYTES))
        .group(|route| {
            route.post("/wishes", wishes::store);
            route.patch("/wishes/mine", wishes::update);
        });
    route.delete("/wishes/mine/media", wish_media::destroy);
    route
        .get("/wishes/{wish}/media", wish_media::show)
        .middleware(cache_only_files);
    route.post("/rsvps", rsvps::store);
    route.patch("/rsvps/mine", rsvps::update);
}

/// The marketing site's pages, registered once for each language: Arabic at their own addresses, English under `/en`.
/// Each handler reads the language from the path (`Lang`), and each page served is counted as a `view`.
fn marketing_pages(route: &mut Router, landing: bool) {
    route.middleware(count_views).group(|route| {
        if landing {
            route.get("/", marketing::landing::show);
        }
        route.get("/templates", marketing::templates::index);
        route.get("/templates/{theme}", marketing::templates::show);
        route.get("/pricing", marketing::pricing::show);
        route.get("/help", marketing::help::show);
        for policy in ["/terms", "/privacy", "/refunds"] {
            route.get(policy, marketing::legal::show);
        }
    });
}

/// The platform's own pages, at `APP_URL`'s host.
fn platform(route: &mut Router, hosts: &Hosts, registration_open: bool) {
    // With `PLATFORM_HOME_INVITATION` set, Arabic's `/` alone redirects; every other marketing page still answers.
    match &hosts.home_invitation {
        Some(slug) => {
            route.redirect("/", &hosts.url_of(slug));
            marketing_pages(route, false);
        }
        None => marketing_pages(route, true),
    }
    route.prefix("/en").group(|route| marketing_pages(route, true));
    route.get("/start", marketing::starts::show);
    route.get("/pay", pay::show);
    // A file kept for a year, fetched by link previews and the gallery: no session, so no cookie, for a crawler.
    route
        .without_middleware::<StartSession>()
        .without_middleware::<PreventRequestForgery>()
        .middleware(cache_only_files)
        .group(|route| {
            route.get("/templates/{theme}/card.jpg", marketing::template_cards::show);
        });
    // Fetched by crawlers, which would otherwise leave a session row each time.
    route
        .without_middleware::<StartSession>()
        .without_middleware::<PreventRequestForgery>()
        .group(|route| {
            route.get("/robots.txt", marketing::robots::show);
            route.get("/sitemap.xml", marketing::sitemap::show);
        });

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        // Beside the sign-in's own limit per email, one address can't try account after account.
        route
            .post("/login", sessions::store)
            .middleware(Throttle::per_minute(20).bucket("login"));

        route.get("/forgot-password", password_reset_links::create);
        route
            .post("/forgot-password", password_reset_links::store)
            .middleware(Throttle::per_hour(5).bucket("forgot-password"));
        route.get("/reset-password/{token}", password_resets::create);
        route
            .post("/reset-password", password_resets::store)
            .middleware(Throttle::per_hour(10).bucket("reset-password"));

        // Closed until the platform launches: until then there is nothing for a new account to do.
        if registration_open {
            route.get("/register", registrations::create);
            route
                .post("/register", registrations::store)
                .middleware(Throttle::per_hour(5).bucket("register"))
                .middleware(Throttle::per_day(100).bucket("register-everyone").global());
        }
    });

    route.middleware(Authenticate).group(|route| {
        route.delete("/session", sessions::destroy);

        route.get("/account", account::show);
        route.patch("/account/profile", account::profile::update);
        route.patch("/account/currency", account::currency::update);
        // Each of these asks for the current password, so one account gets five tries a minute between them.
        route
            .middleware(Throttle::per_minute(5).bucket("account-password"))
            .group(|route| {
                route.patch("/account/email", account::email::update);
                route.patch("/account/password", account::password::update);
                route.delete("/account/sessions", account::other_sessions::destroy);
                route.delete("/account", account::destroy);
            });

        route.get("/verify-email", email_verification::show);
        route
            .post("/verify-email", email_verification::store)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/verify-email/{id}/{hash}", email_verification_link::show)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));
    });

    route
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            route.get("/admin", admin::show);
            route.get("/dashboard", dashboard::invitations::index);
            route.get("/dashboard/invitations/create", dashboard::invitations::create);
            route.post("/dashboard/invitations", dashboard::invitations::store);

            route
                .prefix("/dashboard/invitations/{invitation}")
                .middleware(follow_renamed_invitations)
                .scope_bindings()
                .group(|route| {
                    route.get("/", dashboard::invitations::show);
                    route.delete("/", dashboard::invitations::destroy);
                    route.get("/overview", dashboard::overviews::show);
                    route.get("/wishes", dashboard::wishes::index);
                    route.get("/package", dashboard::packages::show);
                    route
                        .post("/orders", dashboard::orders::store)
                        .middleware(Throttle::per_hour(10).bucket("orders"));
                    route.get("/orders/{order}", dashboard::orders::show);
                    route.delete("/orders/{order}", dashboard::orders::destroy);
                    route
                        .post("/orders/{order}/confirmation", dashboard::order_confirmations::store)
                        .middleware(Throttle::per_hour(30).bucket("order-confirmations"));
                    route.get("/settings", dashboard::settings::show);
                    route.post("/copies", dashboard::invitation_copies::store);
                    route.get("/preview", dashboard::preview::show);
                    route.post("/publication", dashboard::publication::store);
                    route.delete("/publication", dashboard::publication::destroy);
                    route.post("/archive", dashboard::archive::store);
                    route
                        .patch("/slug", dashboard::slugs::update)
                        .middleware(Throttle::per_hour(10).bucket("slug"));
                    route.delete("/archive", dashboard::archive::destroy);
                    route.get("/share-card", dashboard::share_card::show);
                    route.get("/edit", dashboard::invitations::edit);
                    route.get("/theme", dashboard::theme::edit);
                    route.patch("/theme-settings", dashboard::theme_settings::update);
                    route.put("/draft", dashboard::drafts::update);
                    route.delete("/draft", dashboard::drafts::destroy);
                    route.patch("/theme", dashboard::theme::update);
                    route.post("/update", dashboard::updates::store);
                    route.patch("/details", dashboard::details::update);
                    route.patch("/occasion", dashboard::occasion::update);
                    route.get("/photo", dashboard::photos::show);
                    route.post("/photo", dashboard::photos::store);
                    route.delete("/photo", dashboard::photos::destroy);
                    route.patch("/music", dashboard::music::update);
                    route.patch("/rsvp-settings", dashboard::rsvp_settings::update);
                    route.get("/rsvps", dashboard::rsvps::index);
                    route
                        .get("/rsvps/export", dashboard::rsvp_exports::show)
                        .middleware(Throttle::per_minute(10).bucket("exports"));
                    route
                        .get("/wishes/export", dashboard::wish_exports::show)
                        .middleware(Throttle::per_minute(10).bucket("exports"));
                    route.delete("/rsvps/{rsvp}", dashboard::rsvps::destroy);
                    route.patch("/wishes/{wish}", dashboard::wishes::update);
                    route.delete("/wishes/{wish}", dashboard::wishes::destroy);
                    route.get("/wishes/{wish}/media", dashboard::wish_media::show);
                    route.patch("/wishes/{wish}/media", dashboard::wish_media::update);
                });
        });

    // The couple's bookmark from before the dashboard.
    route.redirect("/admin/login", "/login");
}
