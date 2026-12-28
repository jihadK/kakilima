//! `tbh_message_logs` — catatan pesan keluar SMS/WhatsApp (PLAN-01 §5.2, RK-1).
//!
//! Tidak pernah menyimpan isi kode OTP. `updated_at` mencatat perubahan status dari
//! laporan penyedia (DIKIRIM → TERKIRIM / GAGAL).
use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE tbh_message_logs (
    id                  bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    phone               varchar(16)  NOT NULL,
    user_id             bigint       NULL REFERENCES tbm_users (id) ON DELETE SET NULL,
    purpose             varchar(10)  NOT NULL,
    channel             varchar(10)  NOT NULL,
    provider            varchar(30)  NOT NULL,
    provider_message_id varchar(100) NULL,
    status              varchar(10)  NOT NULL,
    error               varchar(255) NULL,
    created_at          timestamptz  NOT NULL DEFAULT now(),
    updated_at          timestamptz  NOT NULL DEFAULT now(),
    CONSTRAINT tbh_message_logs_purpose_check CHECK (purpose IN ('OTP')),
    CONSTRAINT tbh_message_logs_channel_check CHECK (channel IN ('WHATSAPP', 'SMS', 'LOG')),
    CONSTRAINT tbh_message_logs_status_check CHECK (status IN ('DIKIRIM', 'GAGAL', 'TERKIRIM'))
);
CREATE INDEX tbh_message_logs_phone_created_at_index ON tbh_message_logs (phone, created_at);
CREATE INDEX tbh_message_logs_created_at_index ON tbh_message_logs (created_at);
CREATE INDEX tbh_message_logs_provider_message_id_index ON tbh_message_logs (provider, provider_message_id)
    WHERE provider_message_id IS NOT NULL;
COMMENT ON TABLE tbh_message_logs IS 'Catatan pesan keluar SMS/WhatsApp, tanpa isi OTP (PLAN-01 §5.2)';
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
