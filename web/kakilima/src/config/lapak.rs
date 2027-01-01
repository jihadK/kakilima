use laravel::config::Section;

/// PLAN-02 technical limits (§3.4, D2-02). Deploy settings, not W09 parameters.
#[derive(Debug, Clone, Section)]
pub struct Lapak {
    /// AT2-03: active products per stall.
    #[env("CATALOG_MAX_PRODUCTS", default = 200)]
    pub max_products: u32,
    /// AT2-01: photos per product.
    #[env("CATALOG_MAX_PHOTOS", default = 5)]
    pub max_photos: u32,
    /// AT2-12: active spots per stall.
    #[env("SPOTS_MAX_ACTIVE", default = 10)]
    pub max_spots: u32,
    /// KPT-147: Admin changes within this window share one `LAPAK_DIPERBARUI_ADMIN` notification.
    #[env("ADMIN_CHANGE_NOTIFY_MINUTES", default = 10)]
    pub admin_change_notify_minutes: u32,
    /// AT2-28 / J2-05: replaced public copies (and stall originals) are deleted this much later.
    #[env("MEDIA_DELETE_DELAY_MINUTES", default = 5)]
    pub media_delete_delay_minutes: u32,
}

impl Lapak {
    pub fn current() -> Self {
        laravel::config().section::<Self>().clone()
    }
}
