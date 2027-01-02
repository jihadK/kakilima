use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::TokenMismatch;
use laravel::prelude::*;
use laravel::{Application, inertia, model};

use crate::config::otp::Otp;
use crate::config::proxies::Proxies;
use crate::http::api_errors;
use crate::http::middleware::{HandleInertiaRequests, example_middleware, files_only_on_mounts};
use crate::models::Admin;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<Admin>>();
        })
        // KPT-188: OTP codes in the log and fixed-code test numbers only with APP_ENV=local.
        .booted(|_| async {
            let config = laravel::config();
            config
                .section::<Otp>()
                .check(&config.app.env)
                .map_err(laravel::Error::msg)
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .api_prefix("/api/v1")
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_errors(|errors, _| {
            api_errors::configure(errors);
            errors.render(|_: &TokenMismatch, request, _| {
                if request.header("X-Inertia").is_some() {
                    return Some(
                        Redirect::back()
                            .status(303)
                            .with("status", "Halaman sudah kedaluwarsa. Silakan coba lagi."),
                    );
                }

                None
            });
        })
        .with_middleware(|middleware, config| {
            // BUG-001: behind Nginx every request comes from 127.0.0.1; trust only the listed
            // proxies so per-IP limits see the client. Empty = trust no one (forwarded headers
            // dropped). A bad entry stops start-up rather than silently trusting no one.
            let proxies = &config.section::<Proxies>().trusted;
            if !proxies.is_empty()
                && let Err(error) = middleware.try_trust_proxies(proxies)
            {
                panic!("TRUSTED_PROXIES: {error}");
            }
            // BUG-009: folders under /media, /storage answer 404, never a 500 with a disk path.
            middleware.append(files_only_on_mounts);
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
