//! `tbm_admins` — akun portal Admin (PLAN-01 §5.2, §6.1). Terpisah dari `tbm_users`.
//!
//! - `password` + `remember_token` dipakai guard sesi bawaan (`#[derive(Authenticatable)]`,
//!   login dengan email). Framework menyimpan sidik jari hash sandi di setiap sesi, jadi
//!   mengganti sandi otomatis mengeluarkan sesi lain (AT-26); `password_changed_at` tetap
//!   dicatat untuk tampilan & audit.
//! - Email disimpan huruf kecil (CHECK) agar pencarian login konsisten.
//! - Admin tidak dihapus, hanya `is_active = false` (dirujuk riwayat & audit).
use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE tbm_admins (
    id                   bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    name                 varchar(60)  NOT NULL,
    email                varchar(120) NOT NULL,
    password             varchar(255) NOT NULL,
    remember_token       varchar(100) NULL,
    role                 varchar(20)  NOT NULL,
    is_active            boolean      NOT NULL DEFAULT true,
    must_change_password boolean      NOT NULL DEFAULT true,
    password_changed_at  timestamptz  NULL,
    last_login_at        timestamptz  NULL,
    timezone             varchar(32)  NOT NULL DEFAULT 'Asia/Jakarta',
    created_at           timestamptz  NOT NULL DEFAULT now(),
    updated_at           timestamptz  NOT NULL DEFAULT now(),
    CONSTRAINT tbm_admins_role_check CHECK (role IN ('SUPER_ADMIN', 'ADMIN')),
    CONSTRAINT tbm_admins_email_lower_check CHECK (email = lower(email)),
    CONSTRAINT tbm_admins_name_check CHECK (length(btrim(name)) >= 2),
    CONSTRAINT tbm_admins_timezone_check
        CHECK (timezone IN ('Asia/Jakarta', 'Asia/Makassar', 'Asia/Jayapura'))
);
CREATE UNIQUE INDEX tbm_admins_email_unique ON tbm_admins (email);
CREATE INDEX tbm_admins_role_is_active_index ON tbm_admins (role, is_active);
COMMENT ON TABLE tbm_admins IS 'Akun portal Admin (PLAN-01 §5.2)';
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
