//! `tbm_products` — katalog lapak (PLAN-02a §5.1, AT2-01..08, C3-05).
//!
//! - Harga `numeric(12,0)` Rupiah Rp100–Rp10.000.000 (AT2-01). Nama tidak unik (AT2-02).
//! - Hitung stok opsional (AT2-06): `track_stock` mewajibkan `stock_qty`; stok 0 berarti Habis
//!   (CHECK `stock_zero_unavailable`), jadi pemotongan stok PLAN-04 harus mengubah `is_available`
//!   di UPDATE yang sama.
//! - Disembunyikan Admin (AT2-08) = atribut, bukan status: `hidden_by_admin_at` + Admin + alasan
//!   grup `PRODUK_SEMBUNYI` terisi bersama.
//! - Hapus lunak (AT2-07); batas 200 produk aktif per lapak = konfigurasi teknis `.env`, dicek
//!   service (bukan constraint, supaya batasnya bisa diubah tanpa migration).
//! - FK ON DELETE RESTRICT (profil & Admin memakai hapus lunak).
use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE tbm_products (
    id                      bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    seller_profile_id       bigint        NOT NULL
        REFERENCES tbm_seller_profiles (id) ON DELETE RESTRICT,
    name                    varchar(60)   NOT NULL,
    price                   numeric(12,0) NOT NULL,
    unit                    varchar(20)   NULL,
    description             varchar(300)  NULL,
    is_available            boolean       NOT NULL DEFAULT true,
    availability_changed_at timestamptz   NULL,
    sort_order              integer       NOT NULL DEFAULT 0,
    track_stock             boolean       NOT NULL DEFAULT false,
    stock_qty               integer       NULL,
    hidden_by_admin_at      timestamptz   NULL,
    hidden_by_admin_id      bigint        NULL REFERENCES tbm_admins (id) ON DELETE RESTRICT,
    hidden_reason_code      varchar(40)   NULL,
    hidden_note             varchar(255)  NULL,
    created_by_admin_id     bigint        NULL REFERENCES tbm_admins (id) ON DELETE RESTRICT,
    updated_by_admin_at     timestamptz   NULL,
    created_at              timestamptz   NOT NULL DEFAULT now(),
    updated_at              timestamptz   NOT NULL DEFAULT now(),
    deleted_at              timestamptz   NULL,
    CONSTRAINT tbm_products_name_check CHECK (length(btrim(name)) >= 2),
    CONSTRAINT tbm_products_price_check CHECK (price BETWEEN 100 AND 10000000),
    CONSTRAINT tbm_products_unit_check CHECK (unit IS NULL OR length(btrim(unit)) >= 1),
    CONSTRAINT tbm_products_stock_qty_check
        CHECK (stock_qty IS NULL OR stock_qty BETWEEN 0 AND 9999),
    CONSTRAINT tbm_products_track_stock_qty_check CHECK (NOT track_stock OR stock_qty IS NOT NULL),
    CONSTRAINT tbm_products_stock_zero_unavailable_check
        CHECK (NOT track_stock OR stock_qty > 0 OR NOT is_available),
    CONSTRAINT tbm_products_hidden_check CHECK (
        (hidden_by_admin_at IS NULL AND hidden_by_admin_id IS NULL
             AND hidden_reason_code IS NULL AND hidden_note IS NULL)
        OR (hidden_by_admin_at IS NOT NULL AND hidden_by_admin_id IS NOT NULL
             AND hidden_reason_code IS NOT NULL)
    ),
    CONSTRAINT tbm_products_hidden_reason_code_format_check
        CHECK (hidden_reason_code IS NULL OR hidden_reason_code ~ '^[A-Z0-9_]+$')
);
CREATE INDEX tbm_products_seller_sort_index ON tbm_products (seller_profile_id, sort_order, id)
    WHERE deleted_at IS NULL;
COMMENT ON TABLE tbm_products IS 'Katalog dagangan lapak (PLAN-02 §5.1)';
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
