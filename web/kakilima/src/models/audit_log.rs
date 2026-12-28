use laravel::model::model;
use laravel::time::Timestamp;

/// Jejak audit (`tbh_audit_logs`, NFR-08). Jangan menyimpan sandi, token, atau kode OTP.
#[model(table = "tbh_audit_logs")]
pub struct AuditLog {
    pub id: u64,
    /// `ADMIN`, `USER`, atau `SISTEM`.
    pub actor_type: String,
    pub actor_id: Option<u64>,
    pub action: String,
    pub subject_type: Option<String>,
    pub subject_id: Option<u64>,
    pub changes: Option<serde_json::Value>,
    pub ip_address: Option<String>,
    #[default]
    pub created_at: Timestamp,
}
