use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::{LimitUploads, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{
    admin, dashboard, email_verification, email_verification_link, home, invitation, password_reset_links,
    password_resets, registrations, sessions, share_card, wish_media, wishes,
};
use crate::support::hosts::Hosts;

pub fn routes(route: &mut Router, hosts: &Hosts, registration_open: bool) {
    route
        .domain(&hosts.platform)
        .group(|route| platform(route, registration_open));

    // An invitation with a domain of its own answers there too, and sends its couple's old admin links on...
    for (domain, _) in &hosts.own_domains {
        route.domain(domain).group(|route| {
            invitation_routes(route);
            route.redirect("/admin", &format!("{}/dashboard", hosts.platform_url()));
            route.redirect("/admin/login", &format!("{}/login", hosts.platform_url()));
        });
    }

    route
        .domain(&format!("{{invitation}}.{}", hosts.platform))
        .group(invitation_routes);

    route.fallback(async || laravel::abort(404));
}

/// What guests see, at each invitation's host.
fn invitation_routes(route: &mut Router) {
    route.get("/", invitation::show);
    route.get("/og-card.jpg", share_card::show);
    route
        .middleware(LimitUploads::megabytes(wishes::UPLOAD_LIMIT_MEGABYTES))
        .group(|route| {
            route.post("/wishes", wishes::store);
            route.patch("/wishes/mine", wishes::update);
        });
    route.delete("/wishes/mine/media", wish_media::destroy);
    route.get("/wishes/{wish}/media", wish_media::show);
}

/// The platform's own pages, at `APP_URL`'s host.
fn platform(route: &mut Router, registration_open: bool) {
    route.get("/", home::show);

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

            route
                .prefix("/dashboard/invitations/{invitation}")
                .scope_bindings()
                .group(|route| {
                    route.get("/", dashboard::wishes::index);
                    route.get("/preview", dashboard::preview::show);
                    route.get("/share-card", dashboard::share_card::show);
                    route.get("/theme", dashboard::theme::edit);
                    route.patch("/theme", dashboard::theme::update);
                    route.patch("/details", dashboard::details::update);
                    route.patch("/wishes/{wish}", dashboard::wishes::update);
                    route.delete("/wishes/{wish}", dashboard::wishes::destroy);
                    route.get("/wishes/{wish}/media", dashboard::wish_media::show);
                    route.patch("/wishes/{wish}/media", dashboard::wish_media::update);
                });
        });

    // The couple's bookmark from before the dashboard.
    route.redirect("/admin/login", "/login");
}
