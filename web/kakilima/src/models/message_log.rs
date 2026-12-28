use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::MessageChannel;

/// Catatan pesan keluar SMS/WhatsApp (`tbh_message_logs`); tanpa isi kode OTP.
#[model(table = "tbh_message_logs")]
pub struct MessageLog {
    pub id: u64,
    pub phone: String,
    pub user_id: Option<u64>,
    /// `OTP` (rilis 1).
    pub purpose: String,
    pub channel: MessageChannel,
    pub provider: String,
    pub provider_message_id: Option<String>,
    /// `DIKIRIM`, `GAGAL`, atau `TERKIRIM`.
    pub status: String,
    pub error: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
