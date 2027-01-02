//! Handlers for `/api/v1` (contract: `openapi/openapi.yaml`). Thin: read the request, call
//! `crate::services` / `crate::domain`, wrap the result in `{"data": ...}`.

pub mod app_config;
pub mod areas;
pub mod auth;
pub mod categories;
pub mod me;
pub mod nearby_sellers;
pub mod seller_contacts;
pub mod sellers;
