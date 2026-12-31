//! `GET /api/v1/categories` — E09 `listCategories`. `ETag` / 304 and `Cache-Control` come from
//! `CacheHeaders` on the route.

use laravel::prelude::*;
use serde_json::json;

use crate::services::categories;

pub async fn index() -> laravel::Result<Response> {
    let categories = categories::active().await?;

    Ok(Json(json!({ "data": categories })).into_response())
}
