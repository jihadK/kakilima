//! `tbm_categories` — kategori dagangan (PLAN-01 §5.2, §10.1, AT-09).
//!
//! Kategori yang dipakai lapak hanya dinonaktifkan (`is_active`), tidak dihapus; FK dari
//! `tbm_seller_profiles` ON DELETE RESTRICT menjaga hal itu. Unik nama/slug hanya untuk baris
//! yang belum dihapus (soft delete).
use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE tbm_categories (
    id         bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    name       varchar(40)  NOT NULL,
    slug       varchar(40)  NOT NULL,
    icon_path  varchar(255) NULL,
    sort_order smallint     NOT NULL DEFAULT 0,
    is_active  boolean      NOT NULL DEFAULT true,
    created_at timestamptz  NOT NULL DEFAULT now(),
    updated_at timestamptz  NOT NULL DEFAULT now(),
    deleted_at timestamptz  NULL,
    CONSTRAINT tbm_categories_slug_format_check CHECK (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$'),
    CONSTRAINT tbm_categories_name_check CHECK (length(btrim(name)) >= 2)
);
CREATE UNIQUE INDEX tbm_categories_name_unique ON tbm_categories (lower(name))
    WHERE deleted_at IS NULL;
CREATE UNIQUE INDEX tbm_categories_slug_unique ON tbm_categories (slug) WHERE deleted_at IS NULL;
CREATE INDEX tbm_categories_is_active_sort_order_index ON tbm_categories (is_active, sort_order);
COMMENT ON TABLE tbm_categories IS 'Kategori dagangan (PLAN-01 §5.2)';
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
