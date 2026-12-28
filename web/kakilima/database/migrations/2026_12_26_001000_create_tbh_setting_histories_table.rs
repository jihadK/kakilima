//! `tbh_setting_histories` — riwayat perubahan parameter (PLAN-01 §5.2, §3.1 aturan §5.1).
//!
//! Append-only: trigger menolak UPDATE/DELETE. Fungsi trigger memakai PL/pgSQL (bahasa
//! trusted bawaan), tidak butuh superuser.
use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE tbh_setting_histories (
    id         bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    setting_id bigint       NOT NULL REFERENCES tbs_settings (id) ON DELETE RESTRICT,
    old_value  jsonb        NOT NULL,
    new_value  jsonb        NOT NULL,
    reason     varchar(255) NOT NULL,
    admin_id   bigint       NOT NULL REFERENCES tbm_admins (id) ON DELETE RESTRICT,
    created_at timestamptz  NOT NULL DEFAULT now(),
    CONSTRAINT tbh_setting_histories_reason_check CHECK (length(btrim(reason)) > 0)
);
CREATE INDEX tbh_setting_histories_setting_id_created_at_index
    ON tbh_setting_histories (setting_id, created_at);
CREATE INDEX tbh_setting_histories_admin_id_created_at_index
    ON tbh_setting_histories (admin_id, created_at);
COMMENT ON TABLE tbh_setting_histories IS 'Riwayat parameter sistem, append-only (PLAN-01 §5.2)';

CREATE FUNCTION tbh_reject_change() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'Tabel % hanya boleh ditambah (append-only)', TG_TABLE_NAME
        USING ERRCODE = 'restrict_violation';
END;
$$;

CREATE TRIGGER tbh_setting_histories_append_only
    BEFORE UPDATE OR DELETE ON tbh_setting_histories
    FOR EACH ROW EXECUTE FUNCTION tbh_reject_change();
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
