//! E09: active categories for the apps, in the order the Admin set in W08.

use laravel::db;
use laravel::storage;
use laravel::url;
use serde::Serialize;

/// Category icons live on the public disk (W08 uploads them there).
const ICON_DISK: &str = "public";

/// Shown for a category without its own icon (`icon_url` is always a URL in the spec).
pub const FALLBACK_ICON_PATH: &str = "/icons/kategori-default.png";

/// One E09 item (`Category` in `openapi/openapi.yaml`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PublicCategory {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub icon_url: String,
}

#[derive(Debug, db::FromRow)]
struct CategoryRow {
    id: i64,
    name: String,
    slug: String,
    icon_path: Option<String>,
}

pub async fn active() -> laravel::Result<Vec<PublicCategory>> {
    let rows = db::query!(
        "SELECT id, name, slug, icon_path
         FROM tbm_categories
         WHERE is_active AND deleted_at IS NULL
         ORDER BY sort_order, name"
    )
    .select_as::<CategoryRow>()
    .await?;

    let mut categories = Vec::with_capacity(rows.len());
    for row in rows {
        let icon_url = icon_url(row.icon_path.as_deref()).await?;
        categories.push(PublicCategory {
            id: row.id,
            name: row.name,
            slug: row.slug,
            icon_url,
        });
    }

    Ok(categories)
}

/// `icon_url` of a category (E09, and the category inside E30/E31 items).
pub async fn icon_url(icon_path: Option<&str>) -> laravel::Result<String> {
    match icon_path {
        Some(path) => storage::disk(ICON_DISK)?.url(path).await,
        None => Ok(url::to(FALLBACK_ICON_PATH)),
    }
}
