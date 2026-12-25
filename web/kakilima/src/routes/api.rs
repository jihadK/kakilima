//! Routes for the mobile apps, served under `/api/v1` (`api_prefix` in `src/app.rs`).
//! The contract lives in `openapi/openapi.yaml`; change the spec first, then these routes.

use laravel::prelude::*;

use crate::http::handlers::health;

pub fn routes(route: &mut Router) {
    route.get("/health", health::show);
}
