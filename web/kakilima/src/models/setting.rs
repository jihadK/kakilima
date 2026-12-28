use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Parameter sistem (`tbs_settings`, PLAN-01 §6.5).
#[model(table = "tbs_settings")]
pub struct Setting {
    pub id: u64,
    pub code: String,
    pub setting_group: String,
    pub label: String,
    pub description: Option<String>,
    pub value_type: SettingValueType,
    pub value: serde_json::Value,
    pub default_value: serde_json::Value,
    pub min_value: Option<serde_json::Value>,
    pub max_value: Option<serde_json::Value>,
    pub step: Option<Decimal>,
    pub unit: Option<String>,
    #[default]
    pub is_public: bool,
    pub updated_by_admin_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SettingValueType {
    Int,
    Decimal,
    Money,
    Percent,
    DayTime,
    Time,
    Text,
}

/// Riwayat perubahan parameter, append-only (`tbh_setting_histories`).
#[model(table = "tbh_setting_histories")]
pub struct SettingHistory {
    pub id: u64,
    pub setting_id: u64,
    pub old_value: serde_json::Value,
    pub new_value: serde_json::Value,
    pub reason: String,
    pub admin_id: u64,
    #[default]
    pub created_at: Timestamp,
}
