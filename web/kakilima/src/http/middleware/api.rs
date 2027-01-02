//! Middleware for the mobile API `/api/v1` (PLAN-01 §5.4, §7.1, D-21, D-26).
//!
//! Rate limits use the framework's `Throttle` (token bucket, counts kept in the default cache
//! store: `tbs_cache` with `CACHE_STORE=database`, no Redis). Limits come from the `Api` config
//! section so they can be raised without a code change.

use laravel::config::Section;
use laravel::http::middleware::Throttle;
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::validation::InvalidInput;

use crate::config::api::Api;
use crate::config::otp::Otp;
use crate::domain::app::{self, AppConflict, AppVersion, Scope};
use crate::http::guards::current_token;

/// Guest browsing (E09, E10, E19, later the PLAN-03 map): per IP per minute and per day, one count
/// shared by every route in the group.
#[middleware]
pub async fn guest_browse_ip(api: Section<Api>, request: Request, next: Next) -> laravel::Result<Response> {
    Throttle::per_minute(api.rate_limit_jelajah_ip_per_menit.max(1))
        .and(Limit::per_day(api.rate_limit_jelajah_ip_per_hari.max(1)))
        .bucket("jelajah-ip")
        .handle(request, next)
        .await
}

/// Guest browsing per `X-Install-Id`. Without a valid UUID only the IP limits apply.
#[middleware]
pub async fn guest_browse_install(api: Section<Api>, request: Request, next: Next) -> laravel::Result<Response> {
    let Some(install_id) = app::install_id(request.header("x-install-id")) else {
        return Ok(next.run(request).await);
    };

    Throttle::per_minute(api.rate_limit_jelajah_install_per_menit.max(1))
        .bucket("jelajah-install")
        .by(format!("install:{install_id}"))
        .handle(request, next)
        .await
}

/// Public endpoints other than E10 and `/health`: an unknown `X-App-Id` is 422, then an
/// `X-App-Version` below the app's minimum (or missing / unreadable) is 426 (D-21).
#[middleware]
pub async fn public_app(api: Section<Api>, request: Request, next: Next) -> laravel::Result<Response> {
    let app = app::header_app(request.header("x-app-id")).map_err(app_id_error)?;
    let minimum = api.minimum_versions()?.for_request(app);

    if AppVersion::header_needs_upgrade(request.header("x-app-version"), minimum) {
        laravel::abort!(426);
    }

    Ok(next.run(request).await)
}

/// 422 `DATA_TIDAK_VALID` with `errors.X-App-Id`.
pub fn app_id_error(conflict: AppConflict) -> laravel::Error {
    let mut errors = InvalidInput::new();
    errors.add("X-App-Id", conflict.message());
    errors.into()
}

/// E01 / E02: the general public limit per IP (§5.4, D-25).
#[middleware]
pub async fn otp_ip_limit(otp: Section<Otp>, request: Request, next: Next) -> laravel::Result<Response> {
    Throttle::per_minute(otp.rate_limit_publik_ip_per_menit.max(1))
        .bucket("otp-ip")
        .handle(request, next)
        .await
}

/// E01 only: codes requested per IP per hour (§5.4), on top of the per-number limits.
#[middleware]
pub async fn otp_send_ip_limit(otp: Section<Otp>, request: Request, next: Next) -> laravel::Result<Response> {
    Throttle::per_hour(otp.rate_limit_ip_per_jam.max(1))
        .bucket("otp-kirim-ip")
        .handle(request, next)
        .await
}

/// Endpoints with a token: 60 requests per minute per token (§5.4). Runs after `AppTokens`.
#[middleware]
pub async fn token_rate_limit(api: Section<Api>, request: Request, next: Next) -> laravel::Result<Response> {
    let token = current_token(&request)?;
    Throttle::per_minute(api.rate_limit_token_per_menit.max(1))
        .bucket("token")
        .by(format!("token:{}", token.id))
        .handle(request, next)
        .await
}

/// Endpoints with a token: the token's scope decides the app and its minimum version (D-21, D-22);
/// `X-App-Id` is ignored.
#[middleware]
pub async fn token_app(api: Section<Api>, request: Request, next: Next) -> laravel::Result<Response> {
    let token = current_token(&request)?;
    let app = Scope::parse(&token.scope).map(Scope::app);
    let minimum = api.minimum_versions()?.for_request(app);

    if AppVersion::header_needs_upgrade(request.header("x-app-version"), minimum) {
        laravel::abort!(426);
    }

    Ok(next.run(request).await)
}

/// E33: numbers revealed per account (PLAN-03 D3-02): 30 per hour and 100 per day.
#[middleware]
pub async fn contact_limit(api: Section<Api>, request: Request, next: Next) -> laravel::Result<Response> {
    let token = current_token(&request)?;
    Throttle::per_hour(api.rate_limit_kontak_per_jam.max(1))
        .and(Limit::per_day(api.rate_limit_kontak_per_hari.max(1)))
        .bucket("kontak")
        .by(format!("user:{}", token.user_id))
        .handle(request, next)
        .await
}
