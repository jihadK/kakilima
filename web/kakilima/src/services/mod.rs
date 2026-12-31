//! Business operations shared by the Admin portal and the API (PLAN-01 §6: "Logika bisnis
//! (verifikasi, parameter, audit) memanggil modul service yang sama dengan API").
//!
//! Each operation loads what it needs, asks `crate::domain` for the decision, and persists the
//! result (with its history and audit rows) in one transaction.

pub mod app_config;
pub mod areas;
pub mod audit;
pub mod browse;
pub mod categories;
pub mod images;
pub mod sellers;
pub mod settings;
