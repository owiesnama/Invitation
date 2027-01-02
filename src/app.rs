use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::TokenMismatch;
use laravel::prelude::*;
use laravel::{Application, inertia, model};

use crate::config::services::{Checkout, CloudflareEmail, Paddle, Registration, Support};
use crate::http::middleware::{HandleInertiaRequests, reject_cross_site_writes};
use crate::models::User;
use crate::routes;
use crate::support::cloudflare_email::{self, CloudflareTransport};
use crate::support::hosts::Hosts;
use crate::support::{checkout, package_requests, paddle_catalog};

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
                .web({
                    let hosts = hosts.clone();
                    move |route| routes::web::routes(route, &hosts, registration_open)
                })
                .api(move |route| routes::api::routes(route, &hosts))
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
        .with_services(|app| {
            app.mail().extend(cloudflare_email::DRIVER, async |app, _mailer| {
                CloudflareTransport::new(app.config().section::<CloudflareEmail>())
            });
        })
        .booted(async |_| {
            // Every console command boots too, `schedule:run` each minute, so only the server says it...
            if !is_serving(std::env::args_os().skip(1)) {
                return;
            }
            let config = laravel::config();
            let warnings = package_requests::startup_warnings(&config.app.env, config.section::<Support>())
                .into_iter()
                .chain(checkout::startup_warnings(
                    config.section::<Checkout>(),
                    config.section::<Paddle>(),
                ))
                .chain(cloudflare_email::startup_warnings(
                    config.section::<laravel::config::mail::Mail>(),
                    config.section::<laravel::config::queue::Queue>(),
                    config.section::<CloudflareEmail>(),
                ));
            for warning in warnings {
                tracing::warn!("{warning}");
            }
            if let Some(warning) = paddle_catalog::startup_warning().await {
                tracing::warn!("{warning}");
            }
        })
}

/// Whether the binary was started to serve: `serve`, or no command at all, or only options, which the framework
/// passes to `serve`. The global options `-n`, `-q` and `-v` (in any combination) and their long forms come first.
fn is_serving(arguments: impl Iterator<Item = std::ffi::OsString>) -> bool {
    let global = |argument: &str| {
        matches!(argument, "--no-interaction" | "--quiet" | "--verbose")
            || argument
                .strip_prefix('-')
                .is_some_and(|flags| !flags.is_empty() && flags.chars().all(|flag| "nqv".contains(flag)))
    };
    let mut arguments = arguments.map(|argument| argument.to_string_lossy().into_owned());

    match arguments.find(|argument| !global(argument)) {
        None => true,
        Some(command) if command == "serve" => true,
        Some(option) => option.starts_with('-') && !matches!(option.as_str(), "-h" | "--help" | "-V" | "--version"),
    }
}

pub fn create() -> Application {
    configure().create()
}
