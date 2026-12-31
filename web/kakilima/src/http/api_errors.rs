//! Error envelope for `/api/v1` (PLAN-01 §7.1, `ErrorResponse` in `openapi/openapi.yaml`):
//! `{"message": "...", "code": "...", "errors": {...}}`, where `errors` appears only on 422.
//!
//! Errors that need their own code (such as `OTP_TUNGGU`) are returned by their handlers as
//! normal responses; this formatter covers every error the framework renders by status.

use laravel::errors::Errors;
use laravel::http::Request;
use laravel::prelude::*;
use laravel::rate_limit::TooManyAttempts;
use laravel::validation::InvalidInput;
use serde_json::json;

pub fn configure(errors: &mut Errors) {
    errors.respond(|response, error, request| {
        if !is_api(request) {
            return response;
        }

        let (code, message) = code_for(response.status().as_u16());
        let mut body = json!({ "message": message, "code": code });

        if let Some(invalid) = error.downcast_ref::<InvalidInput>() {
            body["errors"] = json!(invalid);
        }

        // Same number as the `Retry-After` header the framework sets (spec 0.3.1).
        if let Some(throttled) = error.downcast_ref::<TooManyAttempts>() {
            let wait = *throttled.retry_after();
            let seconds = wait.as_secs() + u64::from(wait.subsec_nanos() > 0);
            body["retry_after"] = json!(seconds.max(1));
        }

        response.with_body(Json(body))
    });
}

fn is_api(request: &Request) -> bool {
    let path = request.path();

    path == "/api" || path.starts_with("/api/")
}

/// The error code and the Indonesian message shown to the user for an HTTP status.
pub fn code_for(status: u16) -> (&'static str, &'static str) {
    match status {
        401 => ("BELUM_MASUK", "Sesi Anda sudah berakhir. Silakan masuk lagi."),
        403 => ("TIDAK_DIIZINKAN", "Anda tidak punya akses untuk aksi ini."),
        404 => ("TIDAK_DITEMUKAN", "Data tidak ditemukan."),
        405 => ("METODE_TIDAK_DIDUKUNG", "Metode permintaan tidak didukung."),
        409 => ("TRANSISI_TIDAK_SAH", "Status tidak bisa diubah dari kondisi sekarang."),
        413 => ("FILE_TERLALU_BESAR", "Ukuran foto maksimal 5 MB."),
        422 => ("DATA_TIDAK_VALID", "Periksa kembali isian Anda."),
        426 => (
            "PERLU_PEMBARUAN",
            "Ada versi baru aplikasi. Perbarui dulu untuk melanjutkan.",
        ),
        429 => (
            "TERLALU_BANYAK_PERMINTAAN",
            "Terlalu banyak permintaan. Coba lagi sebentar lagi.",
        ),
        400..=499 => ("PERMINTAAN_TIDAK_VALID", "Permintaan tidak dapat diproses."),
        _ => ("KESALAHAN_SERVER", "Maaf, terjadi gangguan. Coba lagi."),
    }
}
