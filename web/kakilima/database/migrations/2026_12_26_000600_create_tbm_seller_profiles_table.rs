//! `tbm_seller_profiles` — profil lapak, 1:1 dengan `tbm_users` (PLAN-01 §5.2, §4.1).
//!
//! - `verification_status` = STATUS_FLOW §4, `selling_status` = STATUS_FLOW §3 (persis sama).
//! - Foto KTP wajib untuk jalur `MANDIRI` (CHECK), opsional untuk jalur `ADMIN` (AT-24).
//! - Uang `numeric(12,0)` Rupiah, CHECK >= 0. Zona waktu lapak hanya WIB/WITA/WIT (AT-15).
//! - FK ke `tbm_users` & `tbm_categories` ON DELETE RESTRICT (keduanya soft delete, AT-09).
use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE tbm_seller_profiles (
    id                     bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id                bigint        NOT NULL REFERENCES tbm_users (id) ON DELETE RESTRICT,
    business_name          varchar(60)   NOT NULL,
    category_id            bigint        NOT NULL
        REFERENCES tbm_categories (id) ON DELETE RESTRICT,
    seller_type            varchar(10)   NOT NULL,
    stall_photo_path       varchar(255)  NOT NULL,
    ktp_photo_path         varchar(255)  NULL,
    registration_channel   varchar(10)   NOT NULL,
    verification_status    varchar(30)   NOT NULL,
    submitted_at           timestamptz   NULL,
    verified_at            timestamptz   NULL,
    verified_by_admin_id   bigint        NULL REFERENCES tbm_admins (id) ON DELETE RESTRICT,
    status_reason_code     varchar(40)   NULL,
    status_note            varchar(255)  NULL,
    selling_status         varchar(10)   NOT NULL DEFAULT 'OFFLINE',
    delivery_enabled       boolean       NOT NULL DEFAULT false,
    delivery_fee           numeric(12,0) NOT NULL DEFAULT 0,
    delivery_radius_km     numeric(4,1)  NULL,
    delivery_available_now boolean       NOT NULL DEFAULT false,
    show_contact           boolean       NOT NULL DEFAULT true,
    welcome_seen_at        timestamptz   NULL,
    timezone               varchar(32)   NOT NULL DEFAULT 'Asia/Jakarta',
    timezone_source        varchar(10)   NOT NULL DEFAULT 'OTOMATIS',
    created_by_admin_id    bigint        NULL REFERENCES tbm_admins (id) ON DELETE RESTRICT,
    created_at             timestamptz   NOT NULL DEFAULT now(),
    updated_at             timestamptz   NOT NULL DEFAULT now(),
    deleted_at             timestamptz   NULL,
    CONSTRAINT tbm_seller_profiles_business_name_check CHECK (length(btrim(business_name)) >= 2),
    CONSTRAINT tbm_seller_profiles_seller_type_check
        CHECK (seller_type IN ('KELILING', 'MANGKAL', 'KEDUANYA')),
    CONSTRAINT tbm_seller_profiles_registration_channel_check
        CHECK (registration_channel IN ('ADMIN', 'MANDIRI')),
    CONSTRAINT tbm_seller_profiles_verification_status_check CHECK (verification_status IN (
        'MENUNGGU_VERIFIKASI', 'TERVERIFIKASI', 'DITOLAK', 'NONAKTIF'
    )),
    CONSTRAINT tbm_seller_profiles_selling_status_check
        CHECK (selling_status IN ('OFFLINE', 'BERJUALAN', 'ISTIRAHAT')),
    CONSTRAINT tbm_seller_profiles_ktp_required_check
        CHECK (registration_channel <> 'MANDIRI' OR ktp_photo_path IS NOT NULL),
    CONSTRAINT tbm_seller_profiles_delivery_fee_check CHECK (delivery_fee >= 0),
    CONSTRAINT tbm_seller_profiles_delivery_radius_check
        CHECK (delivery_radius_km IS NULL OR delivery_radius_km > 0),
    CONSTRAINT tbm_seller_profiles_timezone_check
        CHECK (timezone IN ('Asia/Jakarta', 'Asia/Makassar', 'Asia/Jayapura')),
    CONSTRAINT tbm_seller_profiles_timezone_source_check
        CHECK (timezone_source IN ('OTOMATIS', 'ADMIN'))
);
CREATE UNIQUE INDEX tbm_seller_profiles_user_id_unique ON tbm_seller_profiles (user_id)
    WHERE deleted_at IS NULL;
CREATE INDEX tbm_seller_profiles_verification_status_submitted_at_index
    ON tbm_seller_profiles (verification_status, submitted_at);
CREATE INDEX tbm_seller_profiles_category_id_index ON tbm_seller_profiles (category_id);
CREATE INDEX tbm_seller_profiles_selling_status_index ON tbm_seller_profiles (selling_status);
CREATE INDEX tbm_seller_profiles_timezone_index ON tbm_seller_profiles (timezone);
COMMENT ON TABLE tbm_seller_profiles IS 'Profil lapak pedagang (PLAN-01 §5.2)';
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
