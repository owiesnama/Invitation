use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{admin, invitation, wishes};

pub fn routes(route: &mut Router) {
    route.get("/", invitation::show);
    route
        .post("/wishes", wishes::store)
        .middleware(Throttle::per_minute(6).bucket("wishes"));

    route.prefix("/admin").group(|route| {
        route.middleware(RedirectIfAuthenticated).group(|route| {
            route.get("/login", admin::sessions::create);
            route.post("/login", admin::sessions::store);
        });

        route.middleware(Authenticate).group(|route| {
            route.get("/", admin::wishes::index);
            route.patch("/wishes/{wish}", admin::wishes::update);
            route.delete("/wishes/{wish}", admin::wishes::destroy);
            route.delete("/session", admin::sessions::destroy);
        });
    });

    route.fallback(async || laravel::abort(404));
}
