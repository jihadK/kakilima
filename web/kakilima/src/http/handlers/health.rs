//! `GET /api/v1/health` — `HealthResponse` in `openapi/openapi.yaml`.

use std::time::Duration;

use laravel::db;
use laravel::prelude::*;
use serde_json::json;

const DB_CHECK_TIMEOUT: Duration = Duration::from_secs(3);

pub async fn show() -> Response {
    let check = tokio::time::timeout(DB_CHECK_TIMEOUT, db::query!("SELECT 1").statement()).await;

    match check {
        Ok(Ok(_)) => Json(json!({ "status": "ok", "db": "ok" })).into_response(),
        Ok(Err(error)) => {
            tracing::warn!(%error, "health check: database query failed");
            unavailable()
        }
        Err(_) => {
            tracing::warn!("health check: database query timed out");
            unavailable()
        }
    }
}

fn unavailable() -> Response {
    Json(json!({ "status": "error", "db": "error" })).with_status(StatusCode::SERVICE_UNAVAILABLE)
}
