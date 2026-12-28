//! Tabel cache & kunci cache framework, PLAN-01 §5.0.
//!
//! Dinamai `tbs_` lewat env (T-01-a): `DB_CACHE_TABLE=tbs_cache`, `DB_CACHE_LOCK_TABLE=tbs_cache_locks`.
//! Isi kolom mengikuti `laravel::cache::tables!()` 0.5.0 (docs/cache.md) tanpa perubahan.
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tbs_cache", |table| {
            table.string("key").primary();
            table.medium_text("value");
            table.timestamp("expiration").index();
        })
        .await?;

    tx.schema()
        .create("tbs_cache_locks", |table| {
            table.string("key").primary();
            table.string("owner");
            table.timestamp("expiration").index();
        })
        .await
}
