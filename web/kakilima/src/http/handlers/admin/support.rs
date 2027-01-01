//! Small helpers shared by the Admin portal handlers.

use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;
use serde::Serialize;
use serde_json::json;

use crate::domain::phone::Phone;
use crate::domain::timezone;
use crate::models::{ReasonOption, SellerTimezone};
use crate::services::lapak::Rejection;
use crate::services::media::Upload;

pub fn ip(request: &Request) -> String {
    request.ip().to_string()
}

pub fn zone(tz: SellerTimezone) -> timezone::SellerTimezone {
    match tz {
        SellerTimezone::Wib => timezone::SellerTimezone::Wib,
        SellerTimezone::Wita => timezone::SellerTimezone::Wita,
        SellerTimezone::Wit => timezone::SellerTimezone::Wit,
    }
}

/// `{ iana, label }` sent with anything whose times the page must show in a zone.
pub fn zone_json(tz: SellerTimezone) -> serde_json::Value {
    let zone = zone(tz);
    json!({ "iana": zone.iana(), "label": zone.label() })
}

/// `0812-3456-7890` for a stored E.164 number, or the stored text if it does not parse.
pub fn phone_display(e164: &str) -> String {
    Phone::parse(e164).map_or_else(|_| e164.to_owned(), |phone| phone.local_display())
}

pub fn toast(message: impl Into<String>) -> laravel::Result<()> {
    inertia::flash("toast", json!({ "kind": "success", "message": message.into() }))
}

pub fn toast_error(message: impl Into<String>) -> laravel::Result<()> {
    inertia::flash("toast", json!({ "kind": "error", "message": message.into() }))
}

#[derive(Debug, Serialize)]
pub struct ReasonItem {
    pub code: String,
    pub label: String,
}

pub fn reason_items(options: Vec<ReasonOption>) -> Vec<ReasonItem> {
    options
        .into_iter()
        .map(|option| ReasonItem {
            code: option.code,
            label: option.label,
        })
        .collect()
}

/// `LAINNYA` needs a note so the merchant knows what to fix (mockup W05/W06 dialogs).
pub fn note_required(reason_code: &str, note: Option<&str>) -> bool {
    reason_code == "LAINNYA" && note.is_none_or(|note| note.trim().is_empty())
}

pub const NOTE_REQUIRED: &str = "Tulis catatan bila memilih Lainnya.";

/// Maps a refused PLAN-02 write to the portal's error shape ("Kontrak props untuk kl-web").
///
/// Field errors are Inertia validation errors (the API's 422). Conflicts cannot use HTTP 409
/// because Inertia reserves 409 for asset-version reloads, so they redirect back with a
/// `problem: { code, message }` flash plus an error toast; `DATA_BERUBAH` also sets the
/// `updated_at` error so a panel can show its "Bentrok" banner, and `BATAS_TERCAPAI` the `limit`
/// error.
pub fn reject(rejection: Rejection, not_found: &str) -> laravel::Result<Redirect> {
    match rejection {
        Rejection::Invalid(errors) => {
            let mut input = InvalidInput::new();
            for (field, message) in errors {
                input.add(field, message);
            }
            Err(input.into())
        }
        Rejection::Limit(message) => {
            problem("BATAS_TERCAPAI", &message)?;
            let mut input = InvalidInput::new();
            input.add("limit", message);
            Err(input.into())
        }
        Rejection::Conflict { code, message } => {
            problem(code, &message)?;
            if code == crate::domain::version::CODE {
                let mut input = InvalidInput::new();
                input.add("updated_at", message);
                return Err(input.into());
            }
            toast_error(message)?;
            Ok(Redirect::back())
        }
        Rejection::NotFound => {
            problem("TIDAK_DITEMUKAN", not_found)?;
            toast_error(not_found)?;
            Ok(Redirect::back())
        }
    }
}

pub fn problem(code: &str, message: &str) -> laravel::Result<()> {
    inertia::flash("problem", json!({ "code": code, "message": message }))
}

/// The `updated_at` a form loaded. Unparseable text counts as stale (`DATA_BERUBAH`), not as
/// "skip the check".
pub fn version(input: Option<&str>) -> Option<Timestamp> {
    input
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(|text| timezone::parse_instant(text).unwrap_or(Timestamp::UNIX_EPOCH))
}

pub async fn upload(file: &UploadedFile) -> laravel::Result<Upload> {
    Ok(Upload {
        name: file.client_name().to_owned(),
        bytes: file.bytes().await?,
    })
}

pub async fn uploads(files: &[UploadedFile]) -> laravel::Result<Vec<Upload>> {
    let mut all = Vec::with_capacity(files.len());
    for file in files {
        all.push(upload(file).await?);
    }
    Ok(all)
}
