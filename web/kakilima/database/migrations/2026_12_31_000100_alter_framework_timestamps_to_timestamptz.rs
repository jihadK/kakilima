//! Kolom waktu tabel framework (sesi, cache, antrian) menjadi `timestamptz` (U80, BUG-006).
//!
//! `table.timestamp()` 0.5.0 membuat `timestamp without time zone`. Framework menulis & membaca
//! kolom itu sebagai `laravel::time::Timestamp` (UTC); driver PostgreSQL 0.5.0 menerima
//! `TIMESTAMP` maupun `TIMESTAMPTZ` untuk tipe itu, jadi perilaku framework tidak berubah. Nilai
//! lama sudah UTC, maka dikonversi dengan `AT TIME ZONE 'UTC'` (tidak bergantung `TimeZone`
//! sesi). Forward-only; hanya butuh hak pemilik tabel (role aplikasi), tanpa superuser.
use laravel::db::Transaction;

const SQL: &str = r#"
ALTER TABLE tbs_sessions
    ALTER COLUMN last_activity TYPE timestamptz USING last_activity AT TIME ZONE 'UTC';
ALTER TABLE tbs_cache
    ALTER COLUMN expiration TYPE timestamptz USING expiration AT TIME ZONE 'UTC';
ALTER TABLE tbs_cache_locks
    ALTER COLUMN expiration TYPE timestamptz USING expiration AT TIME ZONE 'UTC';
ALTER TABLE tbs_jobs
    ALTER COLUMN reserved_at TYPE timestamptz USING reserved_at AT TIME ZONE 'UTC',
    ALTER COLUMN available_at TYPE timestamptz USING available_at AT TIME ZONE 'UTC',
    ALTER COLUMN created_at TYPE timestamptz USING created_at AT TIME ZONE 'UTC';
ALTER TABLE tbs_failed_jobs
    ALTER COLUMN failed_at TYPE timestamptz USING failed_at AT TIME ZONE 'UTC';
ALTER TABLE job_batches
    ALTER COLUMN created_at TYPE timestamptz USING created_at AT TIME ZONE 'UTC',
    ALTER COLUMN cancelled_at TYPE timestamptz USING cancelled_at AT TIME ZONE 'UTC',
    ALTER COLUMN finished_at TYPE timestamptz USING finished_at AT TIME ZONE 'UTC';
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
