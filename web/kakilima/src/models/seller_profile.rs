use laravel::model::{BelongsTo, HasMany, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Category, SellerSpot, User};

/// Profil lapak pedagang (`tbm_seller_profiles`), 1:1 dengan `tbm_users` (PLAN-01 §5.2).
#[model(table = "tbm_seller_profiles")]
pub struct SellerProfile {
    pub id: u64,
    pub user_id: u64,
    pub business_name: String,
    pub category_id: u64,
    pub seller_type: SellerType,
    pub stall_photo_path: String,
    /// AT2-25: public 640 px / 160 px copies on the `media` disk; `None` until made.
    pub stall_photo_public_path: Option<String>,
    pub stall_photo_thumb_path: Option<String>,
    #[serde(skip)]
    pub ktp_photo_path: Option<String>,
    pub registration_channel: RegistrationChannel,
    pub verification_status: VerificationStatus,
    pub submitted_at: Option<Timestamp>,
    pub verified_at: Option<Timestamp>,
    pub verified_by_admin_id: Option<u64>,
    pub status_reason_code: Option<String>,
    pub status_note: Option<String>,
    #[default]
    pub selling_status: SellingStatus,
    #[default]
    pub delivery_enabled: bool,
    #[default]
    pub delivery_fee: Decimal,
    pub delivery_radius_km: Option<Decimal>,
    #[default]
    pub delivery_available_now: bool,
    #[default]
    pub show_contact: bool,
    pub welcome_seen_at: Option<Timestamp>,
    #[default]
    pub timezone: SellerTimezone,
    #[default]
    pub timezone_source: TimezoneSource,
    /// M0/M4: `KELILING` / `MANGKAL`, the mode the last session ended in.
    pub last_selling_mode: Option<String>,
    /// W15 version (optimistic lock); moves only when the stall settings are saved.
    #[default]
    pub settings_updated_at: Timestamp,
    pub created_by_admin_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub category: BelongsTo<Category>,
    #[has_many]
    pub spots: HasMany<SellerSpot>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SellerType {
    Keliling,
    Mangkal,
    Keduanya,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RegistrationChannel {
    Admin,
    Mandiri,
}

/// STATUS_FLOW §4 — jangan menambah nilai tanpa memperbarui `doc/bpmn/STATUS_FLOW.md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VerificationStatus {
    MenungguVerifikasi,
    Terverifikasi,
    Ditolak,
    Nonaktif,
}

/// STATUS_FLOW §3.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SellingStatus {
    Offline,
    Berjualan,
    Istirahat,
}

/// Zona waktu IANA yang dikenal (WIB/WITA/WIT, PLAN-01 §5.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum SellerTimezone {
    #[serde(rename = "Asia/Jakarta")]
    Wib,
    #[serde(rename = "Asia/Makassar")]
    Wita,
    #[serde(rename = "Asia/Jayapura")]
    Wit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TimezoneSource {
    Otomatis,
    Admin,
}
