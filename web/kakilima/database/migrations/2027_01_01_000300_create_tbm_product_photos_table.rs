//! `tbm_product_photos` — foto produk (PLAN-02a §5.1, AT2-01, AT2-09, KPT-136, KPT-158).
//!
//! - Foto **boleh 0** per produk (KPT-136); maks. 5 dicek service (konfigurasi teknis).
//! - Foto produk memang untuk pembeli, jadi kedua berkas ada di **disk publik** (KPT-158):
//!   `path` = hasil kompres sisi terpanjang 1.080 px, `thumb_path` = 320 px, EXIF dibuang.
//!   Tidak ada salinan privat. Path relatif terhadap root disk (tanpa `/` awal, tanpa `..`).
//! - Tidak dirujuk riwayat → hapus = hapus baris + berkas; ON DELETE CASCADE dari produk.
use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE tbm_product_photos (
    id         bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    product_id bigint       NOT NULL REFERENCES tbm_products (id) ON DELETE CASCADE,
    path       varchar(255) NOT NULL,
    thumb_path varchar(255) NOT NULL,
    sort_order smallint     NOT NULL DEFAULT 0,
    created_at timestamptz  NOT NULL DEFAULT now(),
    CONSTRAINT tbm_product_photos_sort_order_check CHECK (sort_order >= 0),
    CONSTRAINT tbm_product_photos_path_check
        CHECK (path ~ '^[A-Za-z0-9_][A-Za-z0-9_./-]*$' AND path !~ '\.\.'),
    CONSTRAINT tbm_product_photos_thumb_path_check
        CHECK (thumb_path ~ '^[A-Za-z0-9_][A-Za-z0-9_./-]*$' AND thumb_path !~ '\.\.')
);
CREATE INDEX tbm_product_photos_product_sort_index ON tbm_product_photos (product_id, sort_order);
COMMENT ON TABLE tbm_product_photos IS 'Foto produk, disk publik (PLAN-02 §5.1, KPT-158)';
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
