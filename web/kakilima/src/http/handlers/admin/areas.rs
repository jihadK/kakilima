//! W14 panel helpers: search villages/districts (same search as E19) and the village picked
//! automatically for a point.

use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::json;

use crate::domain::area;
use crate::services::{areas, spots};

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
    Ok(Json(json!({ "data": areas::search(&query, limit).await? })).into_response())
}

#[laravel::query]
pub struct Point {
    lat: Option<f64>,
    lng: Option<f64>,
    /// BUG-011: the stall whose own spots may lend their area.
    seller: Option<u64>,
}

pub async fn nearest(Query(point): Query<Point>) -> laravel::Result<Json<serde_json::Value>> {
    let (Some(lat), Some(lng)) = (point.lat, point.lng) else {
        return Ok(Json(json!({ "data": null })));
    };
    Ok(Json(
        json!({ "data": spots::guess_area(lat, lng, point.seller).await? }),
    ))
}
