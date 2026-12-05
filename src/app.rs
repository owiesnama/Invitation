use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::{Application, inertia, model};

use crate::http::middleware::HandleInertiaRequests;
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            // Nginx on the same server forwards every request, so the guest's address is the one it reports...
            middleware.trust_proxies(["127.0.0.1", "::1"]);

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
        .with_errors(|errors, _| {
            errors.respond(|response, _error, request| {
                // An expired form goes back to its page, which tells the guest to try again...
                if response.status() == 419 && request.header("X-Inertia").is_some() {
                    return Redirect::back().status(303).with("status", "expired").into_response();
                }

                response
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
