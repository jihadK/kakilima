use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

/// Dagangan lapak (`tbm_products`, PLAN-02 §5.1). Hapus = lunak (`deleted_at`, AT2-07).
#[model(table = "tbm_products")]
pub struct Product {
    pub id: u64,
    pub seller_profile_id: u64,
    pub name: String,
    pub price: Decimal,
    pub unit: Option<String>,
    pub description: Option<String>,
    #[default]
    pub is_available: bool,
    pub availability_changed_at: Option<Timestamp>,
    #[default]
    pub sort_order: i32,
    #[default]
    pub track_stock: bool,
    pub stock_qty: Option<i32>,
    pub hidden_by_admin_at: Option<Timestamp>,
    pub hidden_by_admin_id: Option<u64>,
    pub hidden_reason_code: Option<String>,
    pub hidden_note: Option<String>,
    pub created_by_admin_id: Option<u64>,
    pub updated_by_admin_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

/// Foto dagangan (`tbm_product_photos`): hanya salinan publik 640/160 px (AT2-26).
#[model(table = "tbm_product_photos")]
pub struct ProductPhoto {
    pub id: u64,
    pub product_id: u64,
    pub path: String,
    pub thumb_path: String,
    #[default]
    pub sort_order: i16,
    #[default]
    pub created_at: Timestamp,
}
