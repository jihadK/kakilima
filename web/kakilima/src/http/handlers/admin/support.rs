//! Small helpers shared by the Admin portal handlers.

use laravel::inertia;
use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::domain::phone::Phone;
use crate::domain::timezone;
use crate::models::{ReasonOption, SellerTimezone};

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
