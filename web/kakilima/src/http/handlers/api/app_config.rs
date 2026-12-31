//! `GET /api/v1/app-config` — E10 `getAppConfig`. Never 426 (D-21): an old app must still read
//! `min_version` and the store link.

use laravel::config::Section;
use laravel::prelude::*;
use serde_json::json;

use crate::config::api::Api;
use crate::config::portal::Portal;
use crate::domain::{app, timezone};
use crate::http::middleware::app_id_error;
use crate::services::app_config;

pub async fn show(api: Section<Api>, portal: Section<Portal>, request: Request) -> laravel::Result<Response> {
    let app = app::required_header_app(request.header("x-app-id")).map_err(app_id_error)?;
    let zone = timezone::display_zone(request.header("x-timezone"));
    let now = laravel::now().timestamp();

    let config = app_config::for_app(app, &api, &portal.play_store_merchant_url, &zone, now).await?;

    Ok(Json(json!({ "data": config })).into_response())
}
