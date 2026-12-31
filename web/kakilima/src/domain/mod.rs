//! Framework-independent business rules for KAKI LIMA (PLAN-01).
//!
//! Nothing in here touches `laravel`, the database, or the network. Handlers, jobs, and the Admin
//! portal load the data, call these functions, and persist the result, so the same rules apply on
//! every path (and survive a move to plain Axum, RK-16).

pub mod app;
pub mod area;
pub mod browse;
pub mod geo;
pub mod name;
pub mod otp;
pub mod params;
pub mod phone;
pub mod seller;
pub mod timezone;
