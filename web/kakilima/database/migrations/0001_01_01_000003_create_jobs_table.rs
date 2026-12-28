//! Tabel antrian framework, PLAN-01 §5.0.
//!
//! Dinamai `tbs_` lewat env (T-01-a): `DB_QUEUE_TABLE=tbs_jobs`, `DB_QUEUE_FAILED_TABLE=tbs_failed_jobs`.
//!
//! PENGECUALIAN prefiks: `job_batches` dan `job_batch_jobs` tetap memakai nama bawaan. Di 0.5.0
//! namanya hanya bisa diganti lewat kode (`config::queue::DatabaseBatches`), bukan env; PLAN-01
//! belum memakai batch, jadi nama bawaan dipertahankan agar konfigurasi tetap bawaan. Tabel
//! `migrations` juga tetap bernama bawaan (dikunci framework).
//!
//! Isi kolom mengikuti `laravel::queue::tables!()` 0.5.0 (docs/queues.md) tanpa perubahan.
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tbs_jobs", |table| {
            table.id();
            table.string("queue");
            table.long_text("payload");
            table.integer("attempts").default(0);
            table.timestamp("reserved_at").nullable();
            table.timestamp("available_at");
            table.timestamp("created_at");

            table.index(["queue", "id"]);
        })
        .await?;

    tx.schema()
        .create("tbs_failed_jobs", |table| {
            table.id();
            table.string("job_id").length(36).unique();
            table.string("connection");
            table.string("queue");
            table.long_text("payload");
            table.long_text("error");
            table.timestamp("failed_at");

            table.index(["connection", "queue", "failed_at"]);
        })
        .await?;

    tx.schema()
        .create("job_batches", |table| {
            table.string("id").length(36).primary();
            table.string("name").nullable();
            table.integer("total_jobs");
            table.integer("pending_jobs");
            table.integer("failed_jobs");
            table.long_text("options");
            table.timestamp("created_at");
            table.timestamp("cancelled_at").nullable();
            table.timestamp("finished_at").nullable();
        })
        .await?;

    tx.schema()
        .create("job_batch_jobs", |table| {
            table.string("batch_id").length(36);
            table.string("job_id").length(36);
            table.string("status").length(16);

            table.primary(["batch_id", "job_id"]);
        })
        .await
}
