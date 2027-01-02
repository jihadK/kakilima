//! Business operations shared by the Admin portal and the API (PLAN-01 §6: "Logika bisnis
//! (verifikasi, parameter, audit) memanggil modul service yang sama dengan API").
//!
//! Each operation loads what it needs, asks `crate::domain` for the decision, and persists the
//! result (with its history and audit rows) in one transaction.

pub mod accounts;
pub mod app_config;
pub mod areas;
pub mod audit;
pub mod browse;
pub mod catalog;
pub mod categories;
pub mod images;
pub mod lapak;
pub mod media;
pub mod otp_login;
pub mod otp_sender;
pub mod sellers;
pub mod selling_sessions;
pub mod settings;
pub mod spots;
pub mod stall_settings;
pub mod tokens;
