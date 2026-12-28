//! W09 system parameters. Everyone may look; only SUPER_ADMIN may change (K-05), enforced by the
//! `super_admin` middleware on the update route.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{InvalidInput, ValidRequest, invalid};
use serde::Serialize;
use serde_json::{Value as Json, json};

use crate::domain::params::{self, ValueType};
use crate::domain::phone::Phone;
use crate::http::handlers::admin::support;
use crate::models::{Admin, AdminRole, Setting};
use crate::services::settings as setting_service;

pub const CONTACT_CODE: &str = "kontak.wa_admin";

/// W09 group headings (PLAN-01 §6.5.1).
pub fn group_label(group: &str) -> &str {
    match group {
        "lokasi" => "Lokasi",
        "pesanan" => "Pesanan",
        "po" => "Open PO",
        "sesi" => "Sesi jualan",
        "request" => "Request barang",
        "cari" => "Pencarian",
        "amn" => "Keamanan & kepercayaan",
        "otp" => "Kode masuk (OTP)",
        "kontak" => "Kontak",
        other => other,
    }
}

/// Compares two stored values by their parsed meaning, so a saved `2.0` equals a seeded `2`.
pub fn same_value(code: &str, left: &Json, right: &Json) -> bool {
    match params::spec(code) {
        Some(spec) => match (spec.parse(left), spec.parse(right)) {
            (Ok(left), Ok(right)) => left == right,
            _ => left == right,
        },
        None => left == right,
    }
}

/// `•••• 1111` for the contact number; other values as stored.
pub fn shown_value(code: &str, value: &Json) -> Json {
    if code != CONTACT_CODE {
        return value.clone();
    }
    match value.as_str().map(Phone::parse) {
        Some(Ok(phone)) => {
            let national = phone.national();
            json!(format!("•••• {}", &national[national.len().saturating_sub(4)..]))
        }
        _ => json!("—"),
    }
}

#[derive(Debug, Serialize, db::FromRow)]
struct LastChange {
    setting_id: i64,
    admin_name: String,
    created_at: Timestamp,
}

pub async fn index(Authenticated(admin): Authenticated<Admin>) -> laravel::Result<Page> {
    let settings = setting_service::all().await?;
    let changes = db::query!(
        "SELECT DISTINCT ON (h.setting_id) h.setting_id, a.name AS admin_name, h.created_at
         FROM tbh_setting_histories h JOIN tbm_admins a ON a.id = h.admin_id
         ORDER BY h.setting_id, h.created_at DESC"
    )
    .select_as::<LastChange>()
    .await?;

    let mut groups: Vec<Json> = Vec::new();
    for setting in &settings {
        let spec = params::spec(&setting.code);
        let last = changes
            .iter()
            .find(|change| u64::try_from(change.setting_id).ok() == Some(setting.id));
        let item = json!({
            "id": setting.id,
            "code": setting.code,
            "label": setting.label,
            "description": setting.description,
            "value_type": setting.value_type,
            "value": shown_value(&setting.code, &setting.value),
            "default_value": shown_value(&setting.code, &setting.default_value),
            "min": setting.min_value,
            "max": setting.max_value,
            "step": setting.step.as_ref().and_then(laravel::numeric::Decimal::to_f64),
            "unit": setting.unit,
            "range_message": spec.map(params::ParamSpec::range_message),
            "is_contact": setting.code == CONTACT_CODE,
            "changed": !same_value(&setting.code, &setting.value, &setting.default_value),
            "last_change": last.map(|change| json!({ "admin_name": change.admin_name, "at": change.created_at })),
        });
        let group = setting.setting_group.as_str();
        match groups.iter_mut().find(|entry| entry["code"] == group) {
            Some(entry) => {
                if let Some(items) = entry["items"].as_array_mut() {
                    items.push(item);
                }
            }
            None => groups.push(json!({
                "code": group,
                "label": group_label(group),
                "local_time": matches!(group, "po"),
                "items": [item],
            })),
        }
    }

    let can_edit = admin.role == AdminRole::SuperAdmin;
    Ok(inertia::render(
        "Admin/Settings/Index",
        props! { groups, can_edit, zone => support::zone_json(admin.timezone) },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct SettingChange {
    #[validate(max_length(40), label = "nilai baru")]
    value: Option<String>,
    days_before: Option<u8>,
    #[validate(max_length(5), label = "jam")]
    time: Option<String>,
    #[validate(required.message("Alasan perubahan wajib diisi."), max_length(255), label = "alasan")]
    reason: String,
    #[serde(default)]
    acknowledged: bool,
}

/// `invalid!` takes a literal field name; the value field here depends on the parameter type.
fn field_error(field: &str, message: &str) -> laravel::Error {
    let mut errors = InvalidInput::new();
    errors.add(field, message);
    errors.into()
}

fn number(text: &str) -> Option<f64> {
    text.trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
}

/// Builds the JSON the domain rule reads from the form fields of the value's type.
fn value_json(value_type: ValueType, form: &SettingChange) -> Result<Json, &'static str> {
    match value_type {
        ValueType::DayTime => match (form.days_before, form.time.as_deref()) {
            (Some(days), Some(time)) => Ok(json!({ "days_before": days, "time": time })),
            _ => Err("Pilih hari dan jam."),
        },
        ValueType::Time => form.time.as_deref().map(|time| json!(time)).ok_or("Pilih jam."),
        ValueType::Text => form
            .value
            .as_deref()
            .map(|text| json!(text.trim()))
            .ok_or("Isi nilai baru."),
        ValueType::Int | ValueType::Decimal | ValueType::Money | ValueType::Percent => form
            .value
            .as_deref()
            .and_then(number)
            .map(|n| json!(n))
            .ok_or("Isi angka yang valid."),
    }
}

pub async fn update(
    Authenticated(admin): Authenticated<Admin>,
    Params(id): Params<u64>,
    form: ValidRequest<SettingChange>,
) -> laravel::Result<Redirect> {
    let settings = setting_service::all().await?;
    let Some(setting) = settings.iter().find(|setting| setting.id == id) else {
        laravel::abort!(404);
    };
    let Some(spec) = params::spec(&setting.code) else {
        laravel::abort!(404);
    };
    if !form.acknowledged {
        invalid!(acknowledged => "Centang dulu bahwa perubahan berlaku untuk transaksi baru.");
    }
    let reason = form.reason.trim();
    if reason.is_empty() {
        invalid!(reason => "Alasan perubahan wajib diisi.");
    }
    let field = match spec.value_type {
        ValueType::DayTime | ValueType::Time => "time",
        _ => "value",
    };
    let value = match value_json(spec.value_type, &form) {
        Ok(value) => value,
        Err(message) => return Err(field_error(field, message)),
    };
    let value = match setting_service::check(&settings, &setting.code, &value) {
        Ok(value) => value,
        Err(messages) => {
            let mut errors = InvalidInput::new();
            for message in messages {
                errors.add(field, message);
            }
            return Err(errors.into());
        }
    };
    if same_value(&setting.code, &value, &setting.value) {
        return Err(field_error(field, "Nilai baru sama dengan nilai sekarang."));
    }

    let setting: &Setting = setting;
    setting_service::change(setting, value, reason, admin.id, Some(&support::ip(form.request()))).await?;
    support::toast("Tersimpan. Berlaku untuk transaksi baru mulai sekarang.")?;

    Ok(Redirect::to("/admin/settings"))
}
