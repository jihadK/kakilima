//! `tbm_areas` — kode wilayah resmi Kemendagri (PLAN-01 §5.2, AT-28, H15/E19, T-01-g, D30).
//!
//! - Semua tingkat disimpan (provinsi → kab/kota → kecamatan → kelurahan/desa) dengan
//!   `parent_code`, agar pilihan wilayah bisa jatuh ke kecamatan/kota bila kelurahan tidak ada
//!   (KPT-117). Nama induk juga didenormalisasi untuk label "Sukajadi, Kec. Sukajadi, Kota Bandung".
//! - `id` identity tetap menjadi PK (konvensi §5.0, E19 mengembalikan `id`); `code` unik dan
//!   menjadi target FK (`parent_code`, `tbm_seller_spots.area_code`).
//! - `lat`/`lng` boleh kosong: data kode resmi tidak memuat titik pusat; titik diisi seeder dari
//!   data centroid bila tersedia (lihat `database/seeders/README.md`).
//! - Kode yang dihapus Kepmendagri baru tidak dihapus, cukup `is_active = false` (bisa dirujuk).
//! - Pencarian rilis 1: prefiks `search_text LIKE 'kata%'` (index `text_pattern_ops`), tanpa
//!   `pg_trgm` (D30: ekstensi hanya bila disetujui pemilik server).
//! - Isi tabel di-seed terpisah: `laravel db:seed areas`.
use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE tbm_areas (
    id            bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    code          varchar(13)   NOT NULL,
    level         varchar(12)   NOT NULL,
    parent_code   varchar(13)   NULL,
    name          varchar(100)  NOT NULL,
    district_name varchar(100)  NULL,
    city_name     varchar(100)  NULL,
    province_name varchar(100)  NULL,
    lat           numeric(10,7) NULL,
    lng           numeric(10,7) NULL,
    timezone      varchar(32)   NOT NULL,
    search_text   text          NOT NULL,
    is_active     boolean       NOT NULL DEFAULT true,
    created_at    timestamptz   NOT NULL DEFAULT now(),
    updated_at    timestamptz   NOT NULL DEFAULT now(),
    CONSTRAINT tbm_areas_code_unique UNIQUE (code),
    CONSTRAINT tbm_areas_parent_code_foreign FOREIGN KEY (parent_code)
        REFERENCES tbm_areas (code) ON DELETE RESTRICT ON UPDATE CASCADE,
    CONSTRAINT tbm_areas_level_check
        CHECK (level IN ('PROVINSI', 'KABKOTA', 'KECAMATAN', 'KELURAHAN')),
    CONSTRAINT tbm_areas_code_format_check CHECK (
        (level = 'PROVINSI'  AND code ~ '^[0-9]{2}$') OR
        (level = 'KABKOTA'   AND code ~ '^[0-9]{2}\.[0-9]{2}$') OR
        (level = 'KECAMATAN' AND code ~ '^[0-9]{2}\.[0-9]{2}\.[0-9]{2}$') OR
        (level = 'KELURAHAN' AND code ~ '^[0-9]{2}\.[0-9]{2}\.[0-9]{2}\.[0-9]{4}$')
    ),
    CONSTRAINT tbm_areas_parent_check CHECK (
        (level = 'PROVINSI' AND parent_code IS NULL) OR
        (level <> 'PROVINSI' AND parent_code IS NOT NULL
            AND code LIKE parent_code || '.%')
    ),
    CONSTRAINT tbm_areas_coordinates_check CHECK (
        (lat IS NULL AND lng IS NULL) OR
        (lat BETWEEN -90 AND 90 AND lng BETWEEN -180 AND 180)
    ),
    CONSTRAINT tbm_areas_timezone_check
        CHECK (timezone IN ('Asia/Jakarta', 'Asia/Makassar', 'Asia/Jayapura'))
);
CREATE INDEX tbm_areas_parent_code_index ON tbm_areas (parent_code);
CREATE INDEX tbm_areas_level_index ON tbm_areas (level);
CREATE INDEX tbm_areas_search_text_prefix_index ON tbm_areas (search_text text_pattern_ops)
    WHERE is_active;
CREATE INDEX tbm_areas_lat_lng_index ON tbm_areas (lat, lng) WHERE lat IS NOT NULL;
COMMENT ON TABLE tbm_areas IS 'Kode wilayah resmi Kemendagri (PLAN-01 §5.2, T-01-g)';
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
