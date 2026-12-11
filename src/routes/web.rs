use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::LimitUploads;
use laravel::prelude::*;

use crate::http::handlers::{admin, invitation, share_card, wish_media, wishes};

pub fn routes(route: &mut Router) {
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

    route.prefix("/admin").group(|route| {
        route.middleware(RedirectIfAuthenticated).group(|route| {
            route.get("/login", admin::sessions::create);
            route.post("/login", admin::sessions::store);
        });

        route.middleware(Authenticate).group(|route| {
            route.get("/", admin::wishes::index);
            route.get("/theme", admin::theme::edit);
            route.patch("/theme", admin::theme::update);
            route.patch("/wedding", admin::wedding::update);
            route.patch("/wishes/{wish}", admin::wishes::update);
            route.patch("/wishes/{wish}/media", admin::wish_media::update);
            route.delete("/wishes/{wish}", admin::wishes::destroy);
            route.delete("/session", admin::sessions::destroy);
        });
    });

    route.fallback(async || laravel::abort(404));
}
