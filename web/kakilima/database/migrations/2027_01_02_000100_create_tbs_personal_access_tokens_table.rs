//! `tbs_personal_access_tokens` — token login app Pembeli & Pedagang (PLAN-01 §5.2, AT-01, AT-19,
//! K-12; KPT-119, KPT-172).
//!
//! Bukan tabel bawaan framework: Personal Access Token Laravel Rust 0.7.0 hanya untuk pengguna
//! *session guard* (di sini Admin portal), sedangkan token app milik `tbm_users`. Bentuk tabel
//! mengikuti tabel bawaan (`personal_access_tokens`): hanya hash SHA-256 rahasia yang disimpan,
//! dicari lewat `id`, satu scope per token (`pembeli` / `pedagang`), `expires_at` wajib (180 hari).
//!
//! Sekalian memasang FK `tbs_device_tokens.access_token_id` yang tertunda (lihat migrasi
//! `create_tbs_device_tokens_table`): mencabut token ikut menghapus token FCM perangkat itu (E03).
use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE tbs_personal_access_tokens (
    id           bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id      bigint      NOT NULL REFERENCES tbm_users (id) ON DELETE CASCADE,
    name         varchar(60) NOT NULL,
    token_hash   char(64)    NOT NULL,
    scope        varchar(10) NOT NULL,
    last_used_at timestamptz NULL,
    expires_at   timestamptz NOT NULL,
    created_at   timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT tbs_personal_access_tokens_token_hash_unique UNIQUE (token_hash),
    CONSTRAINT tbs_personal_access_tokens_token_hash_check CHECK (token_hash ~ '^[0-9a-f]{64}$'),
    CONSTRAINT tbs_personal_access_tokens_scope_check CHECK (scope IN ('pembeli', 'pedagang')),
    CONSTRAINT tbs_personal_access_tokens_name_check CHECK (length(btrim(name)) >= 1)
);
CREATE INDEX tbs_personal_access_tokens_user_id_index ON tbs_personal_access_tokens (user_id);
CREATE INDEX tbs_personal_access_tokens_expires_at_index ON tbs_personal_access_tokens (expires_at);
COMMENT ON TABLE tbs_personal_access_tokens IS
    'Token login app (hash SHA-256, scope pembeli/pedagang, 180 hari) — PLAN-01 §5.2, KPT-172';

UPDATE tbs_device_tokens SET access_token_id = NULL WHERE access_token_id IS NOT NULL;
ALTER TABLE tbs_device_tokens
    ADD CONSTRAINT tbs_device_tokens_access_token_id_foreign
    FOREIGN KEY (access_token_id) REFERENCES tbs_personal_access_tokens (id) ON DELETE CASCADE;
COMMENT ON COLUMN tbs_device_tokens.access_token_id IS
    'Token login pendaftar; dicabut → token FCM ikut terhapus (E03)';
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
