//! Grup alasan `PRODUK_SEMBUNYI` (PLAN-02 §5.1, AT2-08, UR-KAT-07) — Admin menyembunyikan produk.
//!
//! Mengganti CHECK `tbm_reason_options_group_check` seperti yang diminta header migration
//! `tbm_reason_options`. Isi alasan diisi seeder `reason_options` (upsert). Forward-only
//! (Laravel Rust 0.5.0 tidak punya `down`/rollback); hanya butuh hak pemilik tabel.
use laravel::db::Transaction;

const SQL: &str = r#"
ALTER TABLE tbm_reason_options DROP CONSTRAINT tbm_reason_options_group_check;
ALTER TABLE tbm_reason_options ADD CONSTRAINT tbm_reason_options_group_check CHECK (reason_group IN (
    'VERIFIKASI_TOLAK', 'PEDAGANG_NONAKTIF', 'AKUN_NONAKTIF', 'PESANAN_TOLAK', 'PRODUK_SEMBUNYI'
));
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
