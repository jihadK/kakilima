use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::ClientApp;

/// Kode OTP ter-hash (`tbs_otp_codes`, PLAN-01 §5.2, AT-03). Kode polos tidak pernah disimpan.
#[model(table = "tbs_otp_codes")]
pub struct OtpCode {
    pub id: u64,
    pub phone: String,
    #[default]
    pub purpose: OtpPurpose,
    pub app: ClientApp,
    #[serde(skip)]
    pub code_hash: String,
    pub channel: MessageChannel,
    pub expires_at: Timestamp,
    #[default]
    pub attempts: i16,
    pub consumed_at: Option<Timestamp>,
    pub ip_address: String,
    #[default]
    pub created_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OtpPurpose {
    Login,
    GantiNomor,
}

/// Saluran pesan keluar; `LOG` hanya untuk dev.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MessageChannel {
    Whatsapp,
    Sms,
    Log,
}
