//! `GET /api/v1/areas?q=…&limit=…` — E19 `searchAreas`.

use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::json;

use crate::domain::area;
use crate::services::areas;

/// Read leniently and checked by `crate::domain::area`, so a bad value is 422 with the spec's
/// message instead of the framework's 400 for query strings.
#[laravel::query]
pub struct AreaSearch {
    q: Option<String>,
    limit: Option<String>,
}

pub async fn index(Query(search): Query<AreaSearch>) -> laravel::Result<Response> {
    let mut errors = InvalidInput::new();
    let query = area::normalize_query(search.q.as_deref().unwrap_or_default())
        .map_err(|error| errors.add("q", error.message()))
        .ok();
    let limit = area::parse_limit(search.limit.as_deref())
        .map_err(|error| errors.add("limit", error.message()))
        .ok();

    let (Some(query), Some(limit)) = (query, limit) else {
        return Err(errors.into());
    };

    let hits = areas::search(&query, limit).await?;

    Ok(Json(json!({ "data": hits })).into_response())
}
