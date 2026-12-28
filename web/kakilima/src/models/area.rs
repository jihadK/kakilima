use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::SellerTimezone;

/// Wilayah resmi Kemendagri (`tbm_areas`), dipakai H15/E19 (PLAN-01 §5.2, T-01-g).
#[model(table = "tbm_areas")]
pub struct Area {
    pub id: u64,
    pub code: String,
    pub level: AreaLevel,
    pub parent_code: Option<String>,
    pub name: String,
    pub district_name: Option<String>,
    pub city_name: Option<String>,
    pub province_name: Option<String>,
    pub lat: Option<Decimal>,
    pub lng: Option<Decimal>,
    pub timezone: SellerTimezone,
    pub search_text: String,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AreaLevel {
    Provinsi,
    Kabkota,
    Kecamatan,
    Kelurahan,
}
