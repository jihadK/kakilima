//! `tbs_settings` — parameter sistem (konseptual `system_parameters`, PLAN-01 §5.2, §6.5).
//!
//! Kolom `group` (kata kunci SQL) dinamai `setting_group` dan harus sama dengan awalan `code`.
//! Nilai jsonb: INT/DECIMAL/MONEY/PERCENT = angka, `TIME` = "06:00",
//! `DAY_TIME` = {"days_before":1,"time":"20:00"}, `TEXT` = string (atau null bila belum diisi).
//! Jam selalu jam setempat zona lapak (BR-WKT-02). `step` untuk TIME/DAY_TIME dalam menit.
use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE tbs_settings (
    id                  bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    code                varchar(60)   NOT NULL,
    setting_group       varchar(20)   NOT NULL,
    label               varchar(100)  NOT NULL,
    description         varchar(255)  NULL,
    value_type          varchar(10)   NOT NULL,
    value               jsonb         NOT NULL,
    default_value       jsonb         NOT NULL,
    min_value           jsonb         NULL,
    max_value           jsonb         NULL,
    step                numeric(10,2) NULL,
    unit                varchar(20)   NULL,
    is_public           boolean       NOT NULL DEFAULT false,
    updated_by_admin_id bigint        NULL REFERENCES tbm_admins (id) ON DELETE RESTRICT,
    created_at          timestamptz   NOT NULL DEFAULT now(),
    updated_at          timestamptz   NOT NULL DEFAULT now(),
    CONSTRAINT tbs_settings_code_unique UNIQUE (code),
    CONSTRAINT tbs_settings_code_format_check CHECK (code ~ '^[a-z]+\.[a-z0-9_]+$'),
    CONSTRAINT tbs_settings_group_check CHECK (setting_group IN (
        'lokasi', 'sesi', 'pesanan', 'po', 'request', 'cari', 'amn', 'otp', 'kontak'
    )),
    CONSTRAINT tbs_settings_group_prefix_check CHECK (split_part(code, '.', 1) = setting_group),
    CONSTRAINT tbs_settings_value_type_check CHECK (value_type IN (
        'INT', 'DECIMAL', 'MONEY', 'PERCENT', 'DAY_TIME', 'TIME', 'TEXT'
    )),
    CONSTRAINT tbs_settings_unit_check CHECK (unit IS NULL OR unit IN (
        'detik', 'menit', 'jam', 'hari', 'meter', 'km', 'Rp', '%', 'kali'
    )),
    CONSTRAINT tbs_settings_step_check CHECK (step IS NULL OR step > 0)
);
CREATE INDEX tbs_settings_group_index ON tbs_settings (setting_group);
COMMENT ON TABLE tbs_settings IS 'Parameter sistem (PLAN-01 §5.2, §6.5)';
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
