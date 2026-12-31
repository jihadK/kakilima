//! Routes for the mobile apps, served under `/api/v1` (`api_prefix` in `src/app.rs`).
//! The contract lives in `openapi/openapi.yaml`; change the spec first, then these routes.

use laravel::http::middleware::CacheHeaders;
use laravel::prelude::*;

use crate::http::handlers::api::{app_config, areas, categories, nearby_sellers, sellers};
use crate::http::handlers::health;
use crate::http::middleware::{guest_browse_install, guest_browse_ip, public_app};

pub fn routes(route: &mut Router) {
    route.get("/health", health::show);

    // Guest browsing (§7.1a, D-26): rate limits first, then app headers (422), then version (426).
    route
        .middleware((guest_browse_ip, guest_browse_install))
        .group(|route| {
            // E10 checks `X-App-Id` itself and never answers 426 (D-21).
            route.get("/app-config", app_config::show);

            route.middleware(public_app).group(|route| {
                route
                    .get("/categories", categories::index)
                    .middleware(CacheHeaders::new().public().max_age(1.hours()).etag());
                route.get("/areas", areas::index);

                // PLAN-03 E30/E31 (Tahap A). E32 (catalog) and E33 (contact) come with PLAN-02 and
                // the login token.
                route
                    .middleware(CacheHeaders::new().public().max_age(10.seconds()))
                    .group(|route| {
                        route.get("/sellers/nearby", nearby_sellers::index);
                        route.get("/sellers/{id}", sellers::show);
                    });
            });
        });
}
