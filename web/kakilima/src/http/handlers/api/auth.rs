//! Login for both apps (PLAN-01 §7.2): E01 `requestOtp`, E02 `verifyOtp`, E03 `logout`,
//! E17 `logoutAll`, E18 `refreshToken`. Logic lives in `crate::services::otp_login` / `tokens`.

use laravel::config::Section;
use laravel::http::NoContent;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::config::api::Api;
use crate::config::otp::Otp;
use crate::domain::app::AppId;
use crate::domain::otp::locked_message;
use crate::domain::phone::PhoneError;
use crate::domain::timezone::{self, SellerTimezone};
use crate::http::api_errors::{coded, coded_field, coded_retry};
use crate::http::guards::current_token;
use crate::models::MessageChannel;
use crate::services::otp_login::{self, CodeCheck, CodeRequest, RequestError, VerifyError};
use crate::services::{accounts, tokens};

#[laravel::input]
#[validate(anyone)]
pub struct OtpRequestBody {
    #[validate(required, max_length(30), label = "nomor HP")]
    phone: String,
    #[validate(required.message("Aplikasi tidak dikenal."), one_of(["CUSTOMER", "MERCHANT"]).message("Aplikasi tidak dikenal."))]
    app: String,
    #[validate(one_of(["SMS"]).message("Saluran tidak dikenal."))]
    channel: Option<String>,
}

/// E01.
pub async fn request_code(
    api: Section<Api>,
    otp: Section<Otp>,
    body: ValidRequest<OtpRequestBody>,
) -> laravel::Result<Response> {
    let app = AppId::parse(&body.app).ok_or_else(|| laravel::abort(422))?;
    let zone = SellerTimezone::from_header_or_default(body.request().header("x-timezone"));
    let request = CodeRequest {
        phone: &body.phone,
        app,
        sms_only: body.channel.is_some(),
        ip: body.request().ip().to_string(),
    };

    Ok(match otp_login::request_code(request, &api, &otp).await? {
        Ok(sent) => Json(json!({
            "data": {
                "phone": sent.phone.as_str(),
                "channel": channel_code(sent.channel),
                "expires_in": sent.expires_in,
                "resend_in": sent.resend_in,
                "code_length": crate::domain::otp::CODE_LENGTH,
            }
        }))
        .into_response(),
        Err(RequestError::InvalidPhone) => invalid_phone(),
        Err(RequestError::Refused(refusal)) => {
            let now = laravel::now().timestamp();
            coded_retry(
                refusal.code(),
                refusal.message(now, zone),
                refusal.retry_after_secs(now),
            )
        }
        Err(RequestError::NotDelivered) => coded(
            503,
            "OTP_GAGAL_KIRIM",
            "Kode belum bisa dikirim. Coba lagi beberapa saat.",
        ),
    })
}

#[laravel::input]
#[validate(anyone)]
pub struct OtpVerifyBody {
    #[validate(required, max_length(30), label = "nomor HP")]
    phone: String,
    #[validate(required, max_length(6), label = "kode")]
    code: String,
    #[validate(max_length(60), label = "nama HP")]
    device_name: Option<String>,
    #[validate(required.message("Aplikasi tidak dikenal."), one_of(["CUSTOMER", "MERCHANT"]).message("Aplikasi tidak dikenal."))]
    app: String,
}

/// E02.
pub async fn verify_code(api: Section<Api>, body: ValidRequest<OtpVerifyBody>) -> laravel::Result<Response> {
    let app = AppId::parse(&body.app).ok_or_else(|| laravel::abort(422))?;
    let check = CodeCheck {
        phone: &body.phone,
        code: &body.code,
        app,
        device_name: body.device_name.as_deref(),
        ip: body.request().ip().to_string(),
    };

    Ok(match otp_login::verify_code(check, &api).await? {
        Ok(signed_in) => {
            let zone = timezone::display_zone(body.request().header("x-timezone"));
            let user = accounts::me(&signed_in.user, &signed_in.token.token, &zone).await?;
            let mut data = token_json(&signed_in.token, &zone);
            data["is_new_user"] = json!(signed_in.is_new_user);
            data["user"] = user;
            Json(json!({ "data": data })).into_response()
        }
        Err(VerifyError::InvalidPhone) => invalid_phone(),
        Err(VerifyError::Locked { until }) => {
            let now = laravel::now().timestamp();
            let wait = until.duration_since(now).as_secs().max(1);
            coded_retry("OTP_TERKUNCI", locked_message(wait), wait)
        }
        Err(VerifyError::Wrong { remaining }) => {
            let outcome = crate::domain::otp::VerifyOutcome::Wrong { remaining };
            coded(422, "OTP_SALAH", outcome.message().unwrap_or_default())
        }
        Err(VerifyError::Expired) => coded(410, "OTP_KEDALUWARSA", "Kode sudah tidak berlaku. Minta kode baru."),
        Err(VerifyError::Deactivated) => coded(
            403,
            "AKUN_DINONAKTIFKAN",
            "Akun Anda dinonaktifkan. Hubungi Admin KAKI LIMA.",
        ),
    })
}

#[laravel::input]
#[validate(anyone)]
pub struct LogoutBody {
    #[validate(max_length(512))]
    fcm_token: Option<String>,
}

/// E03. The body is optional.
pub async fn logout(request: Request) -> laravel::Result<Response> {
    let token = current_token(&request)?;
    let fcm_token = if request.header("content-length").is_some_and(|length| length != "0") {
        request.validate::<LogoutBody>().await?.fcm_token
    } else {
        None
    };
    tokens::revoke(&token, fcm_token.as_deref()).await?;

    Ok(NoContent.into_response())
}

/// E17.
pub async fn logout_all(request: Request) -> laravel::Result<Response> {
    let token = current_token(&request)?;
    tokens::revoke_all(token.user_id).await?;

    Ok(NoContent.into_response())
}

/// E18: always a fresh token (same scope, a new 180 days); the old one stops working.
pub async fn refresh(api: Section<Api>, request: Request) -> laravel::Result<Response> {
    let token = current_token(&request)?;
    let Some(issued) = tokens::rotate(&token, api.token_policy()).await? else {
        laravel::abort!(401);
    };
    let zone = timezone::display_zone(request.header("x-timezone"));

    Ok(Json(json!({ "data": token_json(&issued, &zone) })).into_response())
}

fn token_json(issued: &tokens::Issued, zone: &jiff::tz::TimeZone) -> serde_json::Value {
    json!({
        "token": issued.plain_text,
        "token_type": "Bearer",
        "scope": issued.token.scope,
        "expires_at": timezone::format_in(issued.token.expires_at, zone),
    })
}

fn channel_code(channel: MessageChannel) -> &'static str {
    match channel {
        MessageChannel::Whatsapp => "WHATSAPP",
        MessageChannel::Sms => "SMS",
        MessageChannel::Log => "LOG",
    }
}

fn invalid_phone() -> Response {
    let message = PhoneError::Empty.message();
    coded_field(PhoneError::CODE, message, "phone", message)
}
