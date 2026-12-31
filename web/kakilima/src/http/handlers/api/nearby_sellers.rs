//! `GET /api/v1/sellers/nearby` — E30 `searchNearbySellers` (PLAN-03).
//!
//! The exact buyer position is rounded here, before anything else sees it (AT3-17), and is never
//! logged: the framework's request log carries the path only, not the query string.

use laravel::config::Section;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::json;

use crate::config::api::Api;
use crate::domain::browse::{self, BrowseInputError, LAT_RANGE, LNG_RANGE, RESULT_LIMIT};
use crate::domain::timezone;
use crate::services::browse::{self as service, NearbySearch};

/// Read leniently and checked by `crate::domain::browse`, so a bad value is 422 with the spec's
/// message. Unknown parameters (such as a future `open_po`) are ignored.
#[laravel::query]
pub struct NearbyQuery {
    lat: Option<String>,
    lng: Option<String>,
    radius_km: Option<String>,
    q: Option<String>,
    category_id: Option<String>,
    mode: Option<String>,
    delivery: Option<String>,
}

pub async fn index(api: Section<Api>, Query(query): Query<NearbyQuery>, request: Request) -> laravel::Result<Response> {
    let params = service::params().await?;
    let mut errors = InvalidInput::new();
    let mut check = |field: &str, error: BrowseInputError| {
        errors.add(field, error.message());
    };

    let lat = browse::parse_axis(query.lat.as_deref(), LAT_RANGE)
        .map_err(|e| check("lat", e))
        .ok();
    let lng = browse::parse_axis(query.lng.as_deref(), LNG_RANGE)
        .map_err(|e| check("lng", e))
        .ok();
    let radius_km = browse::parse_radius(
        query.radius_km.as_deref(),
        params.radius.default_km,
        params.radius.max_km,
    )
    .map_err(|e| check("radius_km", e))
    .ok();
    let keyword = browse::normalize_keyword(query.q.as_deref())
        .map_err(|e| check("q", e))
        .ok();
    let mut category_id = browse::parse_category(query.category_id.as_deref())
        .map_err(|e| check("category_id", e))
        .ok();
    if let Some(Some(id)) = category_id
        && !service::category_exists(id).await?
    {
        check("category_id", BrowseInputError::CategoryInvalid);
        category_id = None;
    }
    let mode = browse::parse_mode(query.mode.as_deref())
        .map_err(|e| check("mode", e))
        .ok();
    let delivery = browse::parse_delivery(query.delivery.as_deref())
        .map_err(|e| check("delivery", e))
        .ok();

    let (Some(lat), Some(lng), Some(radius_km), Some(keyword), Some(category_id), Some(mode), Some(delivery)) =
        (lat, lng, radius_km, keyword, category_id, mode, delivery)
    else {
        return Err(errors.into());
    };

    let search = NearbySearch {
        center: browse::rounded_center(lat, lng),
        radius_km,
        keyword,
        category_id,
        mode,
        delivery,
    };
    let limit = api.search_max_results.clamp(1, RESULT_LIMIT);
    let page = service::nearby(&search, limit, api.search_cache_ttl_seconds).await?;

    let zone = timezone::display_zone(request.header("x-timezone"));
    let now = laravel::now().timestamp();

    Ok(Json(json!({
        "data": page.rows,
        "meta": {
            "center": { "lat": search.center.lat(), "lng": search.center.lng() },
            "radius_km": search.radius_km,
            "radius_max_km": params.radius.max_km,
            "count": page.rows.len(),
            "limit": limit,
            "has_more": page.has_more,
            "refresh_after_s": api.search_refresh_seconds.max(1),
            "server_time": timezone::format_in(now, &zone),
        },
    }))
    .into_response())
}
