//! `tbh_audit_logs` writer. Every data-changing Admin action and every sensitive read (KTP photo)
//! leaves one row (PLAN-01 §6).

use laravel::model::create;
use serde_json::Value as Json;

use crate::models::AuditLog;

/// The record an audit row is about, as `(subject_type, subject_id)`.
#[derive(Debug, Clone, Copy)]
pub struct Subject<'a> {
    pub kind: &'a str,
    pub id: u64,
}

impl<'a> Subject<'a> {
    pub fn new(kind: &'a str, id: u64) -> Self {
        Self { kind, id }
    }
}

/// Writes one row for an action an Admin took.
pub async fn admin(
    admin_id: u64,
    action: &str,
    subject: Option<Subject<'_>>,
    changes: Option<Json>,
    ip_address: Option<&str>,
) -> laravel::Result<()> {
    create!(AuditLog {
        actor_type: "ADMIN",
        actor_id: Some(admin_id),
        action,
        subject_type: subject.map(|subject| subject.kind.to_owned()),
        subject_id: subject.map(|subject| subject.id),
        changes,
        ip_address: ip_address.map(|ip| ip.chars().take(45).collect::<String>()),
    })
    .await?;

    Ok(())
}
