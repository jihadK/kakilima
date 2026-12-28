//! `tbm_users` — akun aplikasi HP; satu nomor HP = satu akun (BR-AMN-01, K-16), PLAN-01 §5.2.
//!
//! - `phone` & `pending_phone` E.164. Pembatasan "hanya seluler Indonesia +628" (AT-02) ada di
//!   service; database hanya menjaga format E.164 agar rilis berikutnya tidak perlu migrasi.
//! - Unik `phone` berlaku untuk akun yang belum dihapus (soft delete, PLAN-01 §5.0): nomor yang
//!   didaur ulang operator dapat dipakai akun baru setelah akun lama ditutup.
//! - Kolom `*_by_admin_id` ON DELETE RESTRICT: Admin tidak pernah dihapus (dirujuk audit).
//! - Kode alasan (`deactivated_reason_code`) dicek service terhadap `tbm_reason_options`
//!   grup `AKUN_NONAKTIF` (tanpa FK karena kunci alasan adalah pasangan grup + kode).
use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE tbm_users (
    id                            bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    phone                         varchar(16)  NOT NULL,
    pending_phone                 varchar(16)  NULL,
    pending_phone_expires_at      timestamptz  NULL,
    pending_phone_set_by_admin_id bigint       NULL
        REFERENCES tbm_admins (id) ON DELETE RESTRICT,
    name                          varchar(60)  NULL,
    phone_verified_at             timestamptz  NULL,
    last_login_at                 timestamptz  NULL,
    deactivated_at                timestamptz  NULL,
    deactivated_reason_code       varchar(40)  NULL,
    deactivated_note              varchar(255) NULL,
    deactivated_by_admin_id       bigint       NULL
        REFERENCES tbm_admins (id) ON DELETE RESTRICT,
    created_by_admin_id           bigint       NULL
        REFERENCES tbm_admins (id) ON DELETE RESTRICT,
    created_at                    timestamptz  NOT NULL DEFAULT now(),
    updated_at                    timestamptz  NOT NULL DEFAULT now(),
    deleted_at                    timestamptz  NULL,
    CONSTRAINT tbm_users_phone_e164_check CHECK (phone ~ '^\+[1-9][0-9]{7,14}$'),
    CONSTRAINT tbm_users_pending_phone_e164_check
        CHECK (pending_phone IS NULL OR pending_phone ~ '^\+[1-9][0-9]{7,14}$'),
    CONSTRAINT tbm_users_pending_phone_differs_check
        CHECK (pending_phone IS NULL OR pending_phone <> phone),
    CONSTRAINT tbm_users_pending_phone_pair_check
        CHECK ((pending_phone IS NULL) = (pending_phone_expires_at IS NULL)),
    CONSTRAINT tbm_users_name_check CHECK (name IS NULL OR length(btrim(name)) >= 2)
);
CREATE UNIQUE INDEX tbm_users_phone_unique ON tbm_users (phone) WHERE deleted_at IS NULL;
CREATE UNIQUE INDEX tbm_users_pending_phone_unique ON tbm_users (pending_phone)
    WHERE pending_phone IS NOT NULL AND deleted_at IS NULL;
CREATE INDEX tbm_users_deactivated_at_index ON tbm_users (deactivated_at);
CREATE INDEX tbm_users_created_at_index ON tbm_users (created_at);
COMMENT ON TABLE tbm_users IS 'Akun aplikasi HP, satu nomor satu akun (PLAN-01 §5.2)';
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
