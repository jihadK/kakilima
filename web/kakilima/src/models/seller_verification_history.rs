use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::VerificationStatus;

/// Riwayat transisi verifikasi V1..V7 (`tbh_seller_verification_histories`, PLAN-01 §4.1).
#[model(table = "tbh_seller_verification_histories")]
pub struct SellerVerificationHistory {
    pub id: u64,
    pub seller_profile_id: u64,
    pub from_status: Option<VerificationStatus>,
    pub to_status: VerificationStatus,
    pub transition_code: String,
    /// `ADMIN`, `PEDAGANG`, atau `SISTEM`.
    pub actor_type: String,
    pub actor_id: Option<u64>,
    pub reason_code: Option<String>,
    pub note: Option<String>,
    #[default]
    pub created_at: Timestamp,
}
