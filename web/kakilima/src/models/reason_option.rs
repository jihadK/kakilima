use laravel::model::model;
use laravel::time::Timestamp;

/// Alasan pilihan (`tbm_reason_options`), unik per `reason_group` + `code` (PLAN-01 §6.4).
#[model(table = "tbm_reason_options")]
pub struct ReasonOption {
    pub id: u64,
    pub reason_group: String,
    pub code: String,
    pub label: String,
    pub applies_to: Option<String>,
    #[default]
    pub sort_order: i16,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
