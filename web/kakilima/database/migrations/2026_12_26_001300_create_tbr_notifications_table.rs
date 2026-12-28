//! `tbr_notifications` — kotak notifikasi aplikasi (UR-NTF-02, PLAN-01 §5.2, §8.3).
//!
//! Tabel milik aplikasi (bukan fitur notifikasi framework). `id` uuid dibuat aplikasi
//! (model dengan kunci `Uuid` membuat UUID v7).
use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE tbr_notifications (
    id         uuid         PRIMARY KEY,
    user_id    bigint       NOT NULL REFERENCES tbm_users (id) ON DELETE CASCADE,
    app        varchar(10)  NOT NULL,
    kind       varchar(40)  NOT NULL,
    title      varchar(120) NOT NULL,
    body       text         NOT NULL,
    target     jsonb        NULL,
    read_at    timestamptz  NULL,
    created_at timestamptz  NOT NULL DEFAULT now(),
    CONSTRAINT tbr_notifications_app_check CHECK (app IN ('CUSTOMER', 'MERCHANT')),
    CONSTRAINT tbr_notifications_kind_format_check CHECK (kind ~ '^[A-Z0-9_]+$')
);
CREATE INDEX tbr_notifications_user_app_read_at_index ON tbr_notifications (user_id, app, read_at);
CREATE INDEX tbr_notifications_user_app_created_at_index
    ON tbr_notifications (user_id, app, created_at);
COMMENT ON TABLE tbr_notifications IS 'Kotak notifikasi per app (PLAN-01 §5.2)';
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
