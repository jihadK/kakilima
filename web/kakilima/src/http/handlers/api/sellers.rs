//! `GET /api/v1/sellers/{id}` — E31 `getSeller` (PLAN-03, Detail Lapak).

use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::json;

use crate::domain::browse::{self, LAT_RANGE, LNG_RANGE};
use crate::domain::geo::Coordinate;
use crate::services::browse as service;

#[laravel::query]
pub struct DetailQuery {
    lat: Option<String>,
    lng: Option<String>,
}

pub async fn show(Params(id): Params<i64>, Query(query): Query<DetailQuery>) -> laravel::Result<Response> {
    let center = buyer_center(&query)?;
    let params = service::params().await?;

    match service::detail(id, center, &params).await? {
        Some(seller) => Ok(Json(json!({ "data": seller })).into_response()),
        None => Ok(not_found()),
    }
}

/// Optional, but both or neither (AT3-17: rounded before use).
fn buyer_center(query: &DetailQuery) -> laravel::Result<Option<Coordinate>> {
    let present = |text: &Option<String>| text.as_deref().is_some_and(|text| !text.trim().is_empty());
    if !present(&query.lat) && !present(&query.lng) {
        return Ok(None);
    }

    let mut errors = InvalidInput::new();
    let lat = browse::parse_axis(query.lat.as_deref(), LAT_RANGE)
        .map_err(|error| errors.add("lat", error.message()))
        .ok();
    let lng = browse::parse_axis(query.lng.as_deref(), LNG_RANGE)
        .map_err(|error| errors.add("lng", error.message()))
        .ok();
    match (lat, lng) {
        (Some(lat), Some(lng)) => Ok(Some(browse::rounded_center(lat, lng))),
        _ => Err(errors.into()),
    }
}

/// `SellerNotFound`: the same answer for a missing id and a seller that may not be shown.
fn not_found() -> Response {
    Json(json!({ "message": "Lapak tidak ditemukan.", "code": "TIDAK_DITEMUKAN" }))
        .into_response()
        .with_status(404)
}
