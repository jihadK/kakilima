//! W08 categories: list, add, edit, delete when unused (AT-09), reorder, switch on/off.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;
use laravel::validation::{ValidRequest, invalid};
use serde::Serialize;
use serde_json::json;

use crate::domain::name::{self, CATEGORY_NAME};
use crate::http::handlers::admin::support;
use crate::models::{Admin, Category};
use crate::services::audit::{self, Subject};

/// Category icons are shown in the apps, so they live on the public disk (unlike seller photos).
const ICON_DISK: &str = "public";

#[derive(Debug, Serialize, db::FromRow)]
struct CategoryRow {
    id: i64,
    name: String,
    slug: String,
    icon_path: Option<String>,
    sort_order: i16,
    is_active: bool,
    seller_count: i64,
}

pub async fn index() -> laravel::Result<Page> {
    let categories = db::query!(
        "SELECT c.id, c.name, c.slug, c.icon_path, c.sort_order, c.is_active,
                (SELECT count(*) FROM tbm_seller_profiles s WHERE s.category_id = c.id) AS seller_count
         FROM tbm_categories c
         WHERE c.deleted_at IS NULL
         ORDER BY c.sort_order, c.name"
    )
    .select_as::<CategoryRow>()
    .await?;

    let disk = storage::disk(ICON_DISK)?;
    let mut items = Vec::with_capacity(categories.len());
    for category in categories {
        let icon_url = match &category.icon_path {
            Some(path) => Some(disk.url(path).await?),
            None => None,
        };
        items.push(json!({
            "id": category.id,
            "name": category.name,
            "slug": category.slug,
            "icon_url": icon_url,
            "sort_order": category.sort_order,
            "is_active": category.is_active,
            "seller_count": category.seller_count,
        }));
    }

    Ok(inertia::render(
        "Admin/Categories/Index",
        props! { categories => items },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct CategoryForm {
    #[validate(required, min_length(2), max_length(40), label = "nama")]
    name: String,
    #[validate(
        mimes("png").message("Ikon harus PNG."),
        max_kilobytes(200).message("Ukuran ikon maksimal 200 KB."),
        label = "ikon"
    )]
    icon: Option<UploadedFile>,
    #[serde(default)]
    is_active: bool,
}

fn slugify(name: &str) -> String {
    let mut slug = String::new();
    for c in name.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c);
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
    }
    let slug = slug.trim_end_matches('-').to_owned();
    if slug.is_empty() { "kategori".to_owned() } else { slug }
}

async fn unique_slug(name: &str, except: Option<u64>) -> laravel::Result<String> {
    let base = slugify(name);
    let mut candidate = base.clone();
    for n in 2..100 {
        let taken = Category::query()
            .filter(Category::slug.eq(&candidate))
            .filter(Category::deleted_at.is_null())
            .filter(Category::id.ne(except.unwrap_or(0)))
            .exists()
            .await?;
        if !taken {
            break;
        }
        candidate = format!("{base}-{n}");
    }
    Ok(candidate)
}

/// `name` is already normalized; older rows are compared normalized too (U44, BUG-003).
async fn name_taken(name: &str, except: Option<u64>) -> laravel::Result<bool> {
    let lowered = name.to_lowercase();
    let except = i64::try_from(except.unwrap_or(0)).unwrap_or_default();
    let count = db::query!(
        "SELECT count(*) FROM tbm_categories
         WHERE lower(regexp_replace(btrim(name), '[[:space:]]+', ' ', 'g')) = {lowered} AND id <> {except}"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);
    Ok(count > 0)
}

async fn store_icon(icon: Option<&UploadedFile>) -> laravel::Result<Option<String>> {
    match icon {
        Some(file) => Ok(Some(file.store("categories").disk(ICON_DISK).await?)),
        None => Ok(None),
    }
}

pub async fn store(
    Authenticated(admin): Authenticated<Admin>,
    form: ValidRequest<CategoryForm>,
) -> laravel::Result<Redirect> {
    let Ok(name) = name::normalize(&form.name, CATEGORY_NAME) else {
        invalid!(name => "Nama kategori 2–40 karakter.");
    };
    if name_taken(&name, None).await? {
        invalid!(name => format!("Nama \"{name}\" sudah dipakai."));
    }
    let slug = unique_slug(&name, None).await?;
    let icon_path = store_icon(form.icon.as_ref()).await?;
    let next_order: i64 = db::query!("SELECT coalesce(max(sort_order), 0) + 1 FROM tbm_categories")
        .scalar::<i64>()
        .await?
        .unwrap_or(1);

    let category = create!(Category {
        name: name.clone(),
        slug,
        icon_path,
        sort_order: i16::try_from(next_order).unwrap_or(i16::MAX),
        is_active: form.is_active,
    })
    .await?;
    audit::admin(
        admin.id,
        "category.created",
        Some(Subject::new("category", category.id)),
        Some(json!({ "name": name, "is_active": form.is_active })),
        Some(&support::ip(form.request())),
    )
    .await?;
    support::toast(format!("Kategori {} ditambahkan.", category.name))?;

    Ok(Redirect::to("/admin/categories"))
}

async fn find(id: u64) -> laravel::Result<Category> {
    Category::query()
        .filter(Category::id.eq(id))
        .filter(Category::deleted_at.is_null())
        .first()
        .await?
        .or_abort(404)
}

pub async fn update(
    Authenticated(admin): Authenticated<Admin>,
    Params(id): Params<u64>,
    form: ValidRequest<CategoryForm>,
) -> laravel::Result<Redirect> {
    let mut category = find(id).await?;
    let Ok(name) = name::normalize(&form.name, CATEGORY_NAME) else {
        invalid!(name => "Nama kategori 2–40 karakter.");
    };
    if name_taken(&name, Some(category.id)).await? {
        invalid!(name => format!("Nama \"{name}\" sudah dipakai."));
    }
    let old = json!({ "name": category.name, "is_active": category.is_active });
    let slug = if name == category.name {
        category.slug.clone()
    } else {
        unique_slug(&name, Some(category.id)).await?
    };
    let icon_path = match store_icon(form.icon.as_ref()).await? {
        Some(path) => {
            if let Some(previous) = &category.icon_path {
                storage::disk(ICON_DISK)?.delete(previous).await?;
            }
            Some(path)
        }
        None => category.icon_path.clone(),
    };

    update!(category {
        name: name.clone(),
        slug,
        icon_path,
        is_active: form.is_active,
    })
    .await?;
    audit::admin(
        admin.id,
        "category.updated",
        Some(Subject::new("category", category.id)),
        Some(json!({ "before": old, "after": { "name": name, "is_active": form.is_active } })),
        Some(&support::ip(form.request())),
    )
    .await?;
    support::toast("Kategori tersimpan.")?;

    Ok(Redirect::to("/admin/categories"))
}

async fn seller_count(id: u64) -> laravel::Result<i64> {
    let id = i64::try_from(id).unwrap_or_default();
    Ok(
        db::query!("SELECT count(*) FROM tbm_seller_profiles WHERE category_id = {id}")
            .scalar::<i64>()
            .await?
            .unwrap_or(0),
    )
}

pub async fn destroy(
    Authenticated(admin): Authenticated<Admin>,
    Params(id): Params<u64>,
    request: Request,
) -> laravel::Result<Redirect> {
    let category = find(id).await?;
    let used = seller_count(category.id).await?;
    if used > 0 {
        support::toast_error(format!(
            "{} dipakai {used} lapak dan tidak bisa dihapus. Nonaktifkan saja.",
            category.name
        ))?;
        return Ok(Redirect::to("/admin/categories"));
    }

    let icon = category.icon_path.clone();
    let name = category.name.clone();
    let id = category.id;
    category.delete().await?;
    if let Some(icon) = icon {
        storage::disk(ICON_DISK)?.delete(&icon).await?;
    }
    audit::admin(
        admin.id,
        "category.deleted",
        Some(Subject::new("category", id)),
        Some(json!({ "name": name })),
        Some(&support::ip(&request)),
    )
    .await?;
    support::toast(format!("Kategori {name} dihapus."))?;

    Ok(Redirect::to("/admin/categories"))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Activation {
    #[serde(default)]
    is_active: bool,
}

/// The on/off switch in the table (also the "Nonaktifkan" offer when a category is in use).
pub async fn activation(
    Authenticated(admin): Authenticated<Admin>,
    Params(id): Params<u64>,
    form: ValidRequest<Activation>,
) -> laravel::Result<Redirect> {
    let mut category = find(id).await?;
    let before = category.is_active;
    update!(category {
        is_active: form.is_active
    })
    .await?;
    audit::admin(
        admin.id,
        "category.updated",
        Some(Subject::new("category", category.id)),
        Some(json!({ "is_active": [before, form.is_active] })),
        Some(&support::ip(form.request())),
    )
    .await?;
    support::toast(if form.is_active {
        format!("{} aktif.", category.name)
    } else {
        format!("{} dinonaktifkan. Lapak yang memakainya tetap tampil.", category.name)
    })?;

    Ok(Redirect::to("/admin/categories"))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Order {
    #[validate(required, min_items(1), max_items(500))]
    ids: Vec<u64>,
}

pub async fn reorder(
    Authenticated(admin): Authenticated<Admin>,
    form: ValidRequest<Order>,
) -> laravel::Result<Redirect> {
    let ids = form.ids.clone();
    db::transaction(async |_| {
        for (index, id) in ids.iter().enumerate() {
            let order = i16::try_from(index + 1).unwrap_or(i16::MAX);
            update!(Category::query().filter(Category::id.eq(*id)) { sort_order: order }).await?;
        }
        Ok(())
    })
    .await?;
    audit::admin(
        admin.id,
        "category.reordered",
        None,
        Some(json!({ "ids": ids })),
        Some(&support::ip(form.request())),
    )
    .await?;
    support::toast("Urutan kategori tersimpan.")?;

    Ok(Redirect::to("/admin/categories"))
}
