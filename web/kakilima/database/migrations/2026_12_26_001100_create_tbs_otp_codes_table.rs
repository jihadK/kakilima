//! `tbs_otp_codes` — kode OTP login / ganti nomor (PLAN-01 §5.2, §5.4, AT-03, AT-18).
//!
//! Kode tidak pernah disimpan polos: `code_hash` = HMAC-SHA256 heksadesimal (64 karakter).
//! Data > 30 hari dihapus tugas terjadwal (index `created_at`).
use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE tbs_otp_codes (
    id          bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    phone       varchar(16) NOT NULL,
    purpose     varchar(20) NOT NULL DEFAULT 'LOGIN',
    app         varchar(10) NOT NULL,
    code_hash   char(64)    NOT NULL,
    channel     varchar(10) NOT NULL,
    expires_at  timestamptz NOT NULL,
    attempts    smallint    NOT NULL DEFAULT 0,
    consumed_at timestamptz NULL,
    ip_address  varchar(45) NOT NULL,
    created_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT tbs_otp_codes_phone_e164_check CHECK (phone ~ '^\+[1-9][0-9]{7,14}$'),
    CONSTRAINT tbs_otp_codes_purpose_check CHECK (purpose IN ('LOGIN', 'GANTI_NOMOR')),
    CONSTRAINT tbs_otp_codes_app_check CHECK (app IN ('CUSTOMER', 'MERCHANT')),
    CONSTRAINT tbs_otp_codes_code_hash_check CHECK (code_hash ~ '^[0-9a-f]{64}$'),
    CONSTRAINT tbs_otp_codes_channel_check CHECK (channel IN ('WHATSAPP', 'SMS', 'LOG')),
    CONSTRAINT tbs_otp_codes_attempts_check CHECK (attempts >= 0)
);
CREATE INDEX tbs_otp_codes_phone_created_at_index ON tbs_otp_codes (phone, created_at);
CREATE INDEX tbs_otp_codes_ip_address_created_at_index ON tbs_otp_codes (ip_address, created_at);
CREATE INDEX tbs_otp_codes_created_at_index ON tbs_otp_codes (created_at);
COMMENT ON TABLE tbs_otp_codes IS 'Kode OTP ter-hash (PLAN-01 §5.2)';
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
