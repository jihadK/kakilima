//! Routes for the mobile apps, served under `/api/v1` (`api_prefix` in `src/app.rs`).
//! The contract lives in `openapi/openapi.yaml`; change the spec first, then these routes.

use laravel::auth::{Authenticate, RequireScopes};
use laravel::http::middleware::CacheHeaders;
use laravel::prelude::*;

use crate::domain::app::Scope;
use crate::http::guards::AppTokens;
use crate::http::handlers::api::{app_config, areas, auth, categories, me, nearby_sellers, seller_contacts, sellers};
use crate::http::handlers::health;
use crate::http::middleware::{
    contact_limit, guest_browse_install, guest_browse_ip, otp_ip_limit, otp_send_ip_limit, public_app, token_app,
    token_rate_limit,
};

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

                // PLAN-03 E30/E31 (Tahap A). E32 (catalog) comes with PLAN-02.
                route
                    .middleware(CacheHeaders::new().public().max_age(10.seconds()))
                    .group(|route| {
                        route.get("/sellers/nearby", nearby_sellers::index);
                        route.get("/sellers/{id}", sellers::show);
                    });
            });
        });

    // E01 / E02 login (§5.4): per-IP limits (429), then app headers (422) and version (426).
    route.middleware((otp_ip_limit, public_app)).group(|route| {
        route
            .post("/auth/otp/request", auth::request_code)
            .middleware(otp_send_ip_limit);
        route.post("/auth/otp/verify", auth::verify_code);
    });

    // With a token (AT-01): 401, then 60/min per token (429), then the token app's version (426),
    // then the scope (403 `TIDAK_DIIZINKAN`).
    route
        .middleware((Authenticate::via::<AppTokens>(), token_rate_limit, token_app))
        .group(|route| {
            route.post("/auth/logout", auth::logout);
            route.post("/auth/logout-all", auth::logout_all);
            route.post("/auth/token/refresh", auth::refresh);
            route.get("/me", me::show);
            route.patch("/me", me::update);

            route
                .post("/sellers/{id}/contact", seller_contacts::store)
                .middleware((RequireScopes::all([Scope::Pembeli.code()]), contact_limit));
        });
}
