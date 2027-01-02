//! Framework-independent business rules for KAKI LIMA (PLAN-01, PLAN-02, PLAN-03).
//!
//! Nothing in here touches `laravel`, the database, or the network. Handlers, jobs, and the Admin
//! portal load the data, call these functions, and persist the result, so the same rules apply on
//! every path (and survive a move to plain Axum, RK-16).

pub mod access_token;
pub mod app;
pub mod area;
pub mod browse;
pub mod catalog;
pub mod geo;
pub mod media;
pub mod name;
pub mod otp;
pub mod otp_delivery;
pub mod params;
pub mod phone;
pub mod schedule;
pub mod seller;
pub mod session;
pub mod spots;
pub mod stall;
pub mod timezone;
pub mod version;
