//! Tabel sesi framework (sesi cookie portal Admin), PLAN-01 §5.0.
//!
//! Nama tabel framework yang bisa diatur lewat env memakai prefiks `tbs_` (PLAN-01 §5.0, T-01-a):
//! `SESSION_TABLE=tbs_sessions`. Isi kolom mengikuti `laravel::session::table!()` 0.5.0
//! (docs/session.md) tanpa perubahan; `user_id` berisi id `tbm_admins` (guard sesi Admin).
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tbs_sessions", |table| {
            table.string("id").primary();
            table.foreign_id("user_id").nullable().index();
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.long_text("payload");
            table.timestamp("last_activity").index();
        })
        .await
}
