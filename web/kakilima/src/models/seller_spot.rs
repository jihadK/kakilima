use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::SellerProfile;

/// Tempat mangkal tersimpan (`tbm_seller_spots`, PLAN-01 §5.2).
#[model(table = "tbm_seller_spots")]
pub struct SellerSpot {
    pub id: u64,
    pub seller_profile_id: u64,
    pub name: String,
    pub address: Option<String>,
    pub landmark: Option<String>,
    pub photo_path: Option<String>,
    /// AT2-26: public 640 px / 160 px copies on the `media` disk.
    pub photo_public_path: Option<String>,
    pub photo_thumb_path: Option<String>,
    pub lat: Decimal,
    pub lng: Decimal,
    pub area_code: Option<String>,
    pub custom_area_name: Option<String>,
    #[default]
    pub is_primary: bool,
    pub source: SpotSource,
    pub last_used_at: Option<Timestamp>,
    pub created_by_admin_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub seller_profile: BelongsTo<SellerProfile>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SpotSource {
    Admin,
    Pedagang,
}
