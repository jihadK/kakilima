use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Token FCM per app per perangkat (`tbs_device_tokens`, PLAN-01 §5.2).
#[model(table = "tbs_device_tokens")]
pub struct DeviceToken {
    pub id: u64,
    pub user_id: u64,
    pub app: ClientApp,
    /// Token login pendaftar (FK ke `tbs_personal_access_tokens`, ON DELETE CASCADE).
    pub access_token_id: Option<u64>,
    #[serde(skip)]
    pub token: String,
    pub platform: Platform,
    pub app_version: String,
    pub device_name: Option<String>,
    #[default]
    pub last_seen_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// App yang dipakai: Pembeli (`CUSTOMER`) atau Pedagang (`MERCHANT`), T-01-e.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ClientApp {
    Customer,
    Merchant,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Platform {
    Android,
    Ios,
}
