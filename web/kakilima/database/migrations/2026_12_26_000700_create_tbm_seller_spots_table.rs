//! `tbm_seller_spots` — tempat mangkal tersimpan (PLAN-01 §5.2, AT-14).
//!
//! - Tanpa PostGIS (rilis 1): index `(lat, lng)` untuk saringan bounding box, jarak haversine.
//! - Satu titik utama per lapak (index unik parsial `is_primary`).
//! - `area_code` (opsional) menautkan tempat ke wilayah resmi; `custom_area_name` adalah isian
//!   teks bebas bila nama daerah tidak ada di daftar resmi (KPT-117, T-01-g). Rincian pemakaian
//!   ditetapkan kl-system-analyst di PLAN-03.
use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE tbm_seller_spots (
    id                  bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    seller_profile_id   bigint        NOT NULL
        REFERENCES tbm_seller_profiles (id) ON DELETE RESTRICT,
    name                varchar(60)   NOT NULL,
    address             varchar(255)  NULL,
    landmark            varchar(120)  NULL,
    photo_path          varchar(255)  NULL,
    lat                 numeric(10,7) NOT NULL,
    lng                 numeric(10,7) NOT NULL,
    area_code           varchar(13)   NULL
        REFERENCES tbm_areas (code) ON DELETE RESTRICT ON UPDATE CASCADE,
    custom_area_name    varchar(100)  NULL,
    is_primary          boolean       NOT NULL DEFAULT false,
    source              varchar(10)   NOT NULL,
    last_used_at        timestamptz   NULL,
    created_by_admin_id bigint        NULL REFERENCES tbm_admins (id) ON DELETE RESTRICT,
    created_at          timestamptz   NOT NULL DEFAULT now(),
    updated_at          timestamptz   NOT NULL DEFAULT now(),
    deleted_at          timestamptz   NULL,
    CONSTRAINT tbm_seller_spots_name_check CHECK (length(btrim(name)) >= 1),
    CONSTRAINT tbm_seller_spots_coordinates_check
        CHECK (lat BETWEEN -90 AND 90 AND lng BETWEEN -180 AND 180),
    CONSTRAINT tbm_seller_spots_source_check CHECK (source IN ('ADMIN', 'PEDAGANG')),
    CONSTRAINT tbm_seller_spots_custom_area_name_check
        CHECK (custom_area_name IS NULL OR length(btrim(custom_area_name)) >= 2)
);
CREATE INDEX tbm_seller_spots_seller_profile_id_index ON tbm_seller_spots (seller_profile_id);
CREATE INDEX tbm_seller_spots_lat_lng_index ON tbm_seller_spots (lat, lng);
CREATE INDEX tbm_seller_spots_area_code_index ON tbm_seller_spots (area_code);
CREATE UNIQUE INDEX tbm_seller_spots_primary_unique ON tbm_seller_spots (seller_profile_id)
    WHERE is_primary AND deleted_at IS NULL;
COMMENT ON TABLE tbm_seller_spots IS 'Tempat mangkal tersimpan (PLAN-01 §5.2)';
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
