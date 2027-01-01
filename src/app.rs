use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::TokenMismatch;
use laravel::prelude::*;
use laravel::{Application, inertia, model};

use crate::config::services::Registration;
use crate::http::middleware::{HandleInertiaRequests, reject_cross_site_writes};
use crate::models::User;
use crate::routes;
use crate::support::hosts::Hosts;
use crate::support::package_requests::{self, Contact};

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, config| {
            let hosts = Hosts::of(config);
            let registration_open = config.section::<Registration>().open;

            routing
                .web(move |route| routes::web::routes(route, &hosts, registration_open))
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            // Nginx on the same server forwards every request, so the guest's address is the one it reports...
            middleware.trust_proxies(["127.0.0.1", "::1"]);

            let hosts = Hosts::of(config);
            let mut trusted = vec![hosts.platform.clone(), format!("*.{}", hosts.platform)];
            trusted.extend(hosts.own_domains.into_iter().map(|(domain, _)| domain));
            middleware.trust_hosts(trusted);
            middleware.append(reject_cross_site_writes);

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
        .with_errors(|errors, _| {
            // An expired form goes back to its page, which tells the guest to try again.
            errors.render(|_: &TokenMismatch, request, _| {
                request
                    .header("X-Inertia")
                    .is_some()
                    .then(|| Redirect::back().status(303).with("status", "expired"))
            });
        })
        .booted(async |_| {
            let environment = &laravel::config().app.env;
            if let Some(warning) = package_requests::startup_warning(environment, &Contact::current()) {
                tracing::warn!("{warning}");
            }
        })
}

pub fn create() -> Application {
    configure().create()
}
