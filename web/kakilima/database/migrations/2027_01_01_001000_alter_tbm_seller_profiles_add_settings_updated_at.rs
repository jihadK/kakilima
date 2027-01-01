//! `tbm_seller_profiles.settings_updated_at` — versi khusus formulir Pengaturan lapak (W15, nanti
//! juga H27 app pedagang) untuk kunci optimistik `DATA_BERUBAH` (SPEC-PLAN-02-admin Pertanyaan #6).
//! Hanya naik saat isian pengaturan berubah, sehingga penutupan sesi, V3–V7, atau job sistem yang
//! menyentuh `updated_at` tidak membuat bentrok palsu. Forward-only; hanya butuh hak pemilik tabel.
use laravel::db::Transaction;

const SQL: &str = r#"
ALTER TABLE tbm_seller_profiles
    ADD COLUMN settings_updated_at timestamptz NOT NULL DEFAULT now();
UPDATE tbm_seller_profiles SET settings_updated_at = updated_at;
COMMENT ON COLUMN tbm_seller_profiles.settings_updated_at
    IS 'Versi pengaturan lapak (W15/H27); naik hanya saat isian pengaturan diubah';
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
