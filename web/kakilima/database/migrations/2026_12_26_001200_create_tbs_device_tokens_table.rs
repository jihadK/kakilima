//! `tbs_device_tokens` — token FCM per app per perangkat (PLAN-01 §5.2, §7.3).
//!
//! CATATAN TOKEN LOGIN (KPT-119): Laravel Rust 0.5.0 belum punya Personal Access Token, jadi
//! tabel token login (`tbs_personal_access_tokens`, atau nama bawaan framework bila dikunci)
//! BELUM dibuat. Tabel itu ditambahkan dengan migrasi baru setelah rilis resmi berikutnya
//! (batas tunggu 11 Jan 2027). Sampai saat itu `access_token_id` nullable TANPA FK; FK
//! (ON DELETE CASCADE ke tabel token) ditambahkan di migrasi yang sama dengan tabel token.
use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE tbs_device_tokens (
    id              bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id         bigint       NOT NULL REFERENCES tbm_users (id) ON DELETE CASCADE,
    app             varchar(10)  NOT NULL,
    access_token_id bigint       NULL,
    token           varchar(512) NOT NULL,
    platform        varchar(10)  NOT NULL,
    app_version     varchar(20)  NOT NULL,
    device_name     varchar(60)  NULL,
    last_seen_at    timestamptz  NOT NULL DEFAULT now(),
    created_at      timestamptz  NOT NULL DEFAULT now(),
    updated_at      timestamptz  NOT NULL DEFAULT now(),
    CONSTRAINT tbs_device_tokens_token_unique UNIQUE (token),
    CONSTRAINT tbs_device_tokens_app_check CHECK (app IN ('CUSTOMER', 'MERCHANT')),
    CONSTRAINT tbs_device_tokens_platform_check CHECK (platform IN ('ANDROID', 'IOS'))
);
CREATE INDEX tbs_device_tokens_user_id_app_index ON tbs_device_tokens (user_id, app);
CREATE INDEX tbs_device_tokens_access_token_id_index ON tbs_device_tokens (access_token_id)
    WHERE access_token_id IS NOT NULL;
CREATE INDEX tbs_device_tokens_last_seen_at_index ON tbs_device_tokens (last_seen_at);
COMMENT ON TABLE tbs_device_tokens IS 'Token FCM per app per perangkat (PLAN-01 §5.2)';
COMMENT ON COLUMN tbs_device_tokens.access_token_id IS
    'Token login pendaftar; FK menyusul bersama tabel token (KPT-119)';
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
