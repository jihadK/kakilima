//! `tbm_reason_options` — daftar alasan pilihan (PLAN-01 §5.2, §6.4).
//!
//! Kolom `group` (kata kunci SQL) dinamai `reason_group`. Grup baru dari plan berikutnya
//! ditambahkan dengan migrasi yang mengganti CHECK `tbm_reason_options_group_check`.
use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE tbm_reason_options (
    id           bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    reason_group varchar(30)  NOT NULL,
    code         varchar(40)  NOT NULL,
    label        varchar(100) NOT NULL,
    applies_to   varchar(20)  NULL,
    sort_order   smallint     NOT NULL DEFAULT 0,
    is_active    boolean      NOT NULL DEFAULT true,
    created_at   timestamptz  NOT NULL DEFAULT now(),
    updated_at   timestamptz  NOT NULL DEFAULT now(),
    CONSTRAINT tbm_reason_options_group_check CHECK (reason_group IN (
        'VERIFIKASI_TOLAK', 'PEDAGANG_NONAKTIF', 'AKUN_NONAKTIF', 'PESANAN_TOLAK'
    )),
    CONSTRAINT tbm_reason_options_code_format_check CHECK (code ~ '^[A-Z0-9_]+$'),
    CONSTRAINT tbm_reason_options_applies_to_check
        CHECK (applies_to IS NULL OR applies_to ~ '^[A-Z_]+$')
);
CREATE UNIQUE INDEX tbm_reason_options_group_code_unique ON tbm_reason_options (reason_group, code);
CREATE INDEX tbm_reason_options_group_active_sort_index
    ON tbm_reason_options (reason_group, is_active, sort_order);
COMMENT ON TABLE tbm_reason_options IS 'Daftar alasan pilihan (PLAN-01 §5.2, §6.4)';
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
