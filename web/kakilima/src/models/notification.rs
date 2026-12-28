use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::ClientApp;

/// Kotak notifikasi per app (`tbr_notifications`, UR-NTF-02).
#[model(table = "tbr_notifications")]
pub struct Notification {
    pub id: Uuid,
    pub user_id: u64,
    pub app: ClientApp,
    pub kind: String,
    pub title: String,
    pub body: String,
    pub target: Option<serde_json::Value>,
    pub read_at: Option<Timestamp>,
    #[default]
    pub created_at: Timestamp,
}
