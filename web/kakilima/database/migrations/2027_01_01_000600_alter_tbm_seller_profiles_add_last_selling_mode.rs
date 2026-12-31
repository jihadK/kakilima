//! `tbm_seller_profiles.last_selling_mode` — mode sesi terakhir untuk M0 berikutnya
//! (PLAN-02b §5.2, STATUS_FLOW §3.1 M0/M4, BR-LOK-09). Null = belum pernah berjualan (mode awal
//! dari `seller_type`). Forward-only; hanya butuh hak pemilik tabel.
use laravel::db::Transaction;

const SQL: &str = r#"
ALTER TABLE tbm_seller_profiles
    ADD COLUMN last_selling_mode varchar(10) NULL,
    ADD CONSTRAINT tbm_seller_profiles_last_selling_mode_check
        CHECK (last_selling_mode IS NULL OR last_selling_mode IN ('KELILING', 'MANGKAL'));
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
