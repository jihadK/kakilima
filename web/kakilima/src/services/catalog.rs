//! Katalog lapak (PLAN-02 AT2-01..AT2-08, AT2-24, AT2-26, KPT-136, KPT-147, KPT-160).
//!
//! Used by the Admin portal W13 now and by E40–E45 once merchant tokens exist. The rules live in
//! `domain::catalog`; this module loads, locks, writes, records the audit row, and merges the
//! merchant's notification in one transaction. Photos are rendered before the transaction and
//! removed again when the transaction refuses the change.

use std::collections::HashMap;

use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::json;

use crate::config::lapak::Lapak;
use crate::domain::catalog::{self, FieldError, PhotoPlanError, PhotoSlot, Product as Rules, ProductInput, Stock};
use crate::domain::media::Folder;
use crate::domain::version;
use crate::models::{ClientApp, Notification, Product, ProductPhoto, ReasonOption, SellerProfile};
use crate::services::lapak::{self, AdminMark, Area, Change, Outcome, Rejection};
use crate::services::media::{self, Copies, Upload};

pub const NOT_FOUND_MESSAGE: &str = "Dagangan ini sudah dihapus. Daftar dimuat ulang.";
pub const ORDER_CHANGED_MESSAGE: &str = "Urutan belum tersimpan karena daftar berubah. Daftar dimuat ulang.";
pub const HIDE_NOTE_REQUIRED: &str = "Tulis catatan untuk alasan Lainnya.";

#[derive(Debug, Clone, Serialize)]
pub struct PhotoView {
    pub id: u64,
    /// 640 px
    pub url: Option<String>,
    /// 160 px
    pub thumb_url: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct HiddenView {
    pub reason_code: String,
    pub reason_label: String,
    pub note: Option<String>,
    pub at: Timestamp,
    pub by: Option<String>,
}

/// One W13 row (and later E40 item).
#[derive(Debug, Clone, Serialize)]
pub struct ProductView {
    pub id: u64,
    pub name: String,
    pub price: i64,
    pub price_label: String,
    pub unit: Option<String>,
    pub description: Option<String>,
    pub is_available: bool,
    pub availability_label: &'static str,
    pub track_stock: bool,
    pub stock_qty: Option<i32>,
    pub sort_order: i32,
    pub photos: Vec<PhotoView>,
    pub hidden_by_admin: Option<HiddenView>,
    /// KPT-160: the last change was made by an Admin within 7 days.
    pub updated_by_admin: Option<AdminMark>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Panel / quick-add fields as received (strings, as the domain parses them).
#[derive(Debug, Clone, Default)]
pub struct ProductFields {
    pub name: Option<String>,
    pub price: Option<String>,
    pub unit: Option<String>,
    pub description: Option<String>,
    pub track_stock: Option<bool>,
    pub stock_qty: Option<String>,
    pub is_available: Option<bool>,
}

impl ProductFields {
    fn input(&self) -> (ProductInput<'_>, Option<&'static str>) {
        let flag = self.track_stock.map(|on| if on { "true" } else { "false" });
        (
            ProductInput {
                name: self.name.as_deref(),
                price: self.price.as_deref(),
                unit: self.unit.as_deref(),
                description: self.description.as_deref(),
                track_stock: flag,
                stock_qty: self.stock_qty.as_deref(),
            },
            flag,
        )
    }
}

fn invalid(errors: Vec<FieldError>) -> Rejection {
    Rejection::Invalid(
        errors
            .into_iter()
            .map(|error| (error.field.to_owned(), error.message.to_owned()))
            .collect(),
    )
}

fn photo_rejection(field: &str, uploads: &[Upload], (index, error): (usize, media::PhotoError)) -> Rejection {
    let name = uploads.get(index).map_or("", |upload| upload.name.as_str());
    Rejection::field(field, error.message(name))
}

fn price(product: &Product) -> i64 {
    product.price.to_i64().unwrap_or_default()
}

fn rules_of(product: &Product) -> Rules {
    Rules {
        name: product.name.clone(),
        price: price(product),
        unit: product.unit.clone(),
        description: product.description.clone(),
        is_available: product.is_available,
        stock: Stock {
            track: product.track_stock,
            qty: product.stock_qty,
        },
    }
}

fn snapshot(rules: &Rules) -> serde_json::Value {
    json!({
        "name": rules.name,
        "price": rules.price,
        "unit": rules.unit,
        "description": rules.description,
        "is_available": rules.is_available,
        "track_stock": rules.stock.track,
        "stock_qty": rules.stock.qty,
    })
}

async fn photo_views(product_ids: &[u64]) -> laravel::Result<HashMap<u64, Vec<PhotoView>>> {
    let mut by_product: HashMap<u64, Vec<PhotoView>> = HashMap::new();
    if product_ids.is_empty() {
        return Ok(by_product);
    }
    let photos = ProductPhoto::query()
        .filter(ProductPhoto::product_id.is_in(product_ids.to_vec()))
        .order_by(ProductPhoto::sort_order)
        .order_by(ProductPhoto::id)
        .get()
        .await?;
    for photo in photos {
        let view = PhotoView {
            id: photo.id,
            url: media::url(Some(&photo.path)).await?,
            thumb_url: media::url(Some(&photo.thumb_path)).await?,
        };
        by_product.entry(photo.product_id).or_default().push(view);
    }
    Ok(by_product)
}

async fn active_products(profile_id: u64) -> laravel::Result<Vec<Product>> {
    Product::query()
        .filter(Product::seller_profile_id.eq(profile_id))
        .filter(Product::deleted_at.is_null())
        .order_by(Product::sort_order)
        .order_by(Product::id)
        .get()
        .await
}

async fn reason_labels() -> laravel::Result<HashMap<String, String>> {
    Ok(ReasonOption::query()
        .filter(ReasonOption::reason_group.eq(catalog::HIDE_REASON_GROUP))
        .get()
        .await?
        .into_iter()
        .map(|option| (option.code, option.label))
        .collect())
}

async fn admin_names(ids: impl IntoIterator<Item = u64>) -> laravel::Result<HashMap<u64, String>> {
    let ids: Vec<u64> = ids.into_iter().collect();
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    Ok(crate::models::Admin::query()
        .filter(crate::models::Admin::id.is_in(ids))
        .get()
        .await?
        .into_iter()
        .map(|admin| (admin.id, admin.name))
        .collect())
}

/// W13 table, in `sort_order` (the app's order).
pub async fn list(profile_id: u64) -> laravel::Result<Vec<ProductView>> {
    let products = active_products(profile_id).await?;
    let ids: Vec<u64> = products.iter().map(|product| product.id).collect();
    let mut photos = photo_views(&ids).await?;
    let marks = lapak::admin_marks(profile_id, "product_id", &["product."]).await?;
    let labels = reason_labels().await?;
    let names = admin_names(products.iter().filter_map(|product| product.hidden_by_admin_id)).await?;

    Ok(products
        .into_iter()
        .map(|product| {
            let hidden = match (&product.hidden_by_admin_at, &product.hidden_reason_code) {
                (Some(at), Some(code)) => Some(HiddenView {
                    reason_code: code.clone(),
                    reason_label: labels.get(code).cloned().unwrap_or_else(|| code.clone()),
                    note: product.hidden_note.clone(),
                    at: *at,
                    by: product.hidden_by_admin_id.and_then(|id| names.get(&id).cloned()),
                }),
                _ => None,
            };
            let id = i64::try_from(product.id).unwrap_or_default();
            ProductView {
                id: product.id,
                price: price(&product),
                price_label: catalog::price_label(price(&product)),
                availability_label: catalog::availability_label(product.is_available),
                photos: photos.remove(&product.id).unwrap_or_default(),
                hidden_by_admin: hidden,
                updated_by_admin: marks.get(&id).cloned(),
                name: product.name,
                unit: product.unit,
                description: product.description,
                is_available: product.is_available,
                track_stock: product.track_stock,
                stock_qty: product.stock_qty,
                sort_order: product.sort_order,
                created_at: product.created_at,
                updated_at: product.updated_at,
            }
        })
        .collect())
}

/// W05 "Dagangan" card, W13 filter counts, E21 `products_summary`.
pub async fn summary(profile_id: u64) -> laravel::Result<catalog::Summary> {
    #[derive(db::FromRow)]
    struct Row {
        is_available: bool,
        hidden: bool,
        has_photo: bool,
    }
    let id = i64::try_from(profile_id).unwrap_or_default();
    let rows = db::query!(
        "SELECT p.is_available, p.hidden_by_admin_at IS NOT NULL AS hidden,
                EXISTS (SELECT 1 FROM tbm_product_photos f WHERE f.product_id = p.id) AS has_photo
         FROM tbm_products p
         WHERE p.seller_profile_id = {id} AND p.deleted_at IS NULL"
    )
    .select_as::<Row>()
    .await?;
    let items: Vec<catalog::SummaryItem> = rows
        .into_iter()
        .map(|row| catalog::SummaryItem {
            is_available: row.is_available,
            hidden_by_admin: row.hidden,
            has_photo: row.has_photo,
        })
        .collect();
    Ok(catalog::summary(&items))
}

async fn find(profile_id: u64, product_id: u64) -> laravel::Result<Option<Product>> {
    Product::query()
        .filter(Product::id.eq(product_id))
        .filter(Product::seller_profile_id.eq(profile_id))
        .filter(Product::deleted_at.is_null())
        .first()
        .await
}

async fn find_locked(profile_id: u64, product_id: u64) -> laravel::Result<Option<Product>> {
    Product::query()
        .filter(Product::id.eq(product_id))
        .filter(Product::seller_profile_id.eq(profile_id))
        .filter(Product::deleted_at.is_null())
        .lock_for_update()
        .first()
        .await
}

async fn active_count(profile_id: u64) -> laravel::Result<usize> {
    Ok(Product::query()
        .filter(Product::seller_profile_id.eq(profile_id))
        .filter(Product::deleted_at.is_null())
        .count()
        .await? as usize)
}

async fn insert_photos(product_id: u64, copies: &[Copies], first_order: usize) -> laravel::Result<()> {
    for (offset, copy) in copies.iter().enumerate() {
        create!(ProductPhoto {
            product_id: product_id,
            path: copy.medium.clone(),
            thumb_path: copy.small.clone(),
            sort_order: i16::try_from(first_order + offset).unwrap_or(i16::MAX),
        })
        .await?;
    }
    Ok(())
}

/// Who is acting, for the audit row.
#[derive(Debug, Clone, Copy)]
pub struct Actor<'a> {
    pub admin_id: u64,
    pub ip: Option<&'a str>,
}

/// W13 quick add and panel "Simpan": new product at the top, available by default (AT2-04/05).
pub async fn create(
    profile: &SellerProfile,
    fields: &ProductFields,
    uploads: &[Upload],
    actor: Actor<'_>,
) -> laravel::Result<Outcome<ProductView>> {
    let limits = Lapak::current();
    let (input, _) = fields.input();
    let mut rules = match catalog::validate_new(input) {
        Ok(rules) => rules,
        Err(errors) => return Ok(Err(invalid(errors))),
    };
    if fields.is_available == Some(false) {
        rules.is_available = false;
    }
    if uploads.len() > limits.max_photos as usize {
        return Ok(Err(Rejection::Limit(catalog::PHOTO_LIMIT_MESSAGE.to_owned())));
    }
    if let Err(error) = catalog::check_can_add(active_count(profile.id).await?, limits.max_products as usize) {
        return Ok(Err(Rejection::Limit(error.message().to_owned())));
    }
    let copies = match media::store_many(Folder::Products, uploads).await? {
        Ok(copies) => copies,
        Err(refused) => return Ok(Err(photo_rejection("photos", uploads, refused))),
    };

    let now = laravel::now().timestamp();
    let saved = db::transaction(async |_| {
        lapak::lock_profile(profile.id).await?;
        if let Err(error) = catalog::check_can_add(active_count(profile.id).await?, limits.max_products as usize) {
            return Ok(Err(Rejection::Limit(error.message().to_owned())));
        }
        let smallest = Product::query()
            .filter(Product::seller_profile_id.eq(profile.id))
            .filter(Product::deleted_at.is_null())
            .min::<i32>(Product::sort_order)
            .await?;
        let product = create!(Product {
            seller_profile_id: profile.id,
            name: rules.name.clone(),
            price: Decimal::from(rules.price),
            unit: rules.unit.clone(),
            description: rules.description.clone(),
            is_available: rules.is_available,
            availability_changed_at: Some(now),
            sort_order: catalog::sort_order_for_new(smallest),
            track_stock: rules.stock.track,
            stock_qty: rules.stock.qty,
            created_by_admin_id: Some(actor.admin_id),
            updated_by_admin_at: Some(now),
        })
        .await?;
        insert_photos(product.id, &copies, 0).await?;
        lapak::record(Change {
            admin_id: actor.admin_id,
            profile_id: profile.id,
            action: "product.create",
            summary: format!(
                "Menambah dagangan {} ({})",
                rules.name,
                catalog::price_label(rules.price)
            ),
            item: Some(("product_id", product.id)),
            details: json!({ "after": snapshot(&rules), "photos": copies.len() }),
            ip: actor.ip,
        })
        .await?;
        lapak::notify_change(profile.user_id, Area::Products).await?;
        Ok(Ok(product.id))
    })
    .await;

    let id = match saved {
        Ok(Ok(id)) => id,
        Ok(Err(rejection)) => {
            media::delete_now(copies.iter().flat_map(Copies::paths)).await?;
            return Ok(Err(rejection));
        }
        Err(error) => {
            media::delete_now(copies.iter().flat_map(Copies::paths)).await?;
            return Err(error);
        }
    };
    view(profile.id, id).await
}

async fn view(profile_id: u64, product_id: u64) -> laravel::Result<Outcome<ProductView>> {
    Ok(list(profile_id)
        .await?
        .into_iter()
        .find(|product| product.id == product_id)
        .ok_or(Rejection::NotFound))
}

/// What the panel "Ubah" sends besides the fields.
#[derive(Debug, Clone, Default)]
pub struct PhotoChanges {
    pub uploads: Vec<Upload>,
    pub remove_ids: Vec<i64>,
    /// Existing photo ids in their new order (after removal); `None` keeps the order.
    pub order: Option<Vec<i64>>,
}

/// W13 panel "Simpan" on an existing product (E42). `expected` is the `updated_at` the panel
/// loaded (`None` skips the check).
pub async fn update(
    profile: &SellerProfile,
    product_id: u64,
    fields: &ProductFields,
    photos: &PhotoChanges,
    expected: Option<Timestamp>,
    actor: Actor<'_>,
) -> laravel::Result<Outcome<ProductView>> {
    let limits = Lapak::current();
    let Some(product) = find(profile.id, product_id).await? else {
        return Ok(Err(Rejection::NotFound));
    };
    if version::check(expected, product.updated_at).is_err() {
        return Ok(Err(Rejection::changed()));
    }
    let before = rules_of(&product);
    let (input, _) = fields.input();
    let mut next = match catalog::apply(&before, input) {
        Ok(next) => next,
        Err(errors) => return Ok(Err(invalid(errors))),
    };
    if let Some(available) = fields.is_available {
        match catalog::set_availability(next.stock, available) {
            Ok(available) => next.is_available = available,
            Err(error) => return Ok(Err(invalid(vec![error]))),
        }
    }

    let existing = ProductPhoto::query()
        .filter(ProductPhoto::product_id.eq(product.id))
        .order_by(ProductPhoto::sort_order)
        .order_by(ProductPhoto::id)
        .get()
        .await?;
    let existing_ids: Vec<i64> = existing.iter().map(|photo| photo.id as i64).collect();
    let plan = match catalog::plan_photos(
        &existing_ids,
        &photos.remove_ids,
        photos.order.as_deref(),
        photos.uploads.len(),
        limits.max_photos as usize,
    ) {
        Ok(plan) => plan,
        Err(PhotoPlanError::Limit) => return Ok(Err(Rejection::Limit(catalog::PHOTO_LIMIT_MESSAGE.to_owned()))),
        Err(PhotoPlanError::Order) => return Ok(Err(Rejection::field("photo_order", catalog::PHOTO_ORDER_MESSAGE))),
    };
    // BUG-015: nothing to change → success without audit, "Diubah Admin" mark, or notification.
    let unchanged_photos = plan.len() == existing_ids.len()
        && plan
            .iter()
            .zip(&existing_ids)
            .all(|(slot, id)| *slot == PhotoSlot::Existing(*id));
    if snapshot(&before) == snapshot(&next) && unchanged_photos {
        return view(profile.id, product.id).await;
    }
    let copies = match media::store_many(Folder::Products, &photos.uploads).await? {
        Ok(copies) => copies,
        Err(refused) => return Ok(Err(photo_rejection("photos", &photos.uploads, refused))),
    };
    let removed: Vec<&ProductPhoto> = existing
        .iter()
        .filter(|photo| photos.remove_ids.contains(&(photo.id as i64)))
        .collect();

    let now = laravel::now().timestamp();
    let saved = db::transaction(async |_| {
        let Some(mut locked) = find_locked(profile.id, product.id).await? else {
            return Ok(Err(Rejection::NotFound));
        };
        if locked.updated_at != product.updated_at {
            return Ok(Err(Rejection::changed()));
        }
        let availability_changed_at = if next.is_available == locked.is_available {
            locked.availability_changed_at
        } else {
            Some(now)
        };
        update!(locked {
            name: next.name.clone(),
            price: Decimal::from(next.price),
            unit: next.unit.clone(),
            description: next.description.clone(),
            is_available: next.is_available,
            availability_changed_at: availability_changed_at,
            track_stock: next.stock.track,
            stock_qty: next.stock.qty,
            updated_by_admin_at: Some(now),
        })
        .await?;
        for photo in &removed {
            ProductPhoto::query()
                .filter(ProductPhoto::id.eq(photo.id))
                .delete()
                .await?;
        }
        for (order, slot) in plan.iter().enumerate() {
            let sort_order = i16::try_from(order).unwrap_or(i16::MAX);
            match slot {
                PhotoSlot::Existing(id) => {
                    let id = u64::try_from(*id).unwrap_or_default();
                    update!(ProductPhoto::query().filter(ProductPhoto::id.eq(id)) { sort_order: sort_order }).await?;
                }
                PhotoSlot::New(index) => {
                    if let Some(copy) = copies.get(*index) {
                        insert_photos(product.id, std::slice::from_ref(copy), order).await?;
                    }
                }
            }
        }
        let mut summary = format!("Mengubah dagangan {}", next.name);
        if before.price != next.price {
            summary.push_str(&format!(
                " (harga {} → {})",
                catalog::price_label(before.price),
                catalog::price_label(next.price)
            ));
        }
        lapak::record(Change {
            admin_id: actor.admin_id,
            profile_id: profile.id,
            action: "product.update",
            summary,
            item: Some(("product_id", product.id)),
            details: json!({
                "before": snapshot(&before),
                "after": snapshot(&next),
                "photos_added": copies.len(),
                "photos_removed": removed.len(),
            }),
            ip: actor.ip,
        })
        .await?;
        lapak::notify_change(profile.user_id, Area::Products).await?;
        Ok(Ok(()))
    })
    .await;

    match saved {
        Ok(Ok(())) => {}
        Ok(Err(rejection)) => {
            media::delete_now(copies.iter().flat_map(Copies::paths)).await?;
            return Ok(Err(rejection));
        }
        Err(error) => {
            media::delete_now(copies.iter().flat_map(Copies::paths)).await?;
            return Err(error);
        }
    }
    media::delete_later(
        removed
            .iter()
            .flat_map(|photo| [photo.path.clone(), photo.thumb_path.clone()])
            .collect(),
        Vec::new(),
    )
    .await?;
    view(profile.id, product.id).await
}

/// "+ Foto" on a row: appends photos without opening the panel (no version check).
pub async fn add_photos(
    profile: &SellerProfile,
    product_id: u64,
    uploads: &[Upload],
    actor: Actor<'_>,
) -> laravel::Result<Outcome<ProductView>> {
    let limits = Lapak::current();
    let Some(product) = find(profile.id, product_id).await? else {
        return Ok(Err(Rejection::NotFound));
    };
    if uploads.is_empty() {
        return Ok(Err(Rejection::field("photos", "Pilih foto dulu.")));
    }
    let copies = match media::store_many(Folder::Products, uploads).await? {
        Ok(copies) => copies,
        Err(refused) => return Ok(Err(photo_rejection("photos", uploads, refused))),
    };
    let now = laravel::now().timestamp();
    let saved = db::transaction(async |_| {
        let Some(mut locked) = find_locked(profile.id, product.id).await? else {
            return Ok(Err(Rejection::NotFound));
        };
        let count = ProductPhoto::query()
            .filter(ProductPhoto::product_id.eq(product.id))
            .count()
            .await? as usize;
        if count + copies.len() > limits.max_photos as usize {
            return Ok(Err(Rejection::Limit(catalog::PHOTO_LIMIT_MESSAGE.to_owned())));
        }
        insert_photos(product.id, &copies, count).await?;
        update!(locked {
            updated_by_admin_at: Some(now)
        })
        .await?;
        lapak::record(Change {
            admin_id: actor.admin_id,
            profile_id: profile.id,
            action: "product.update",
            summary: format!("Menambah {} foto {}", copies.len(), locked.name),
            item: Some(("product_id", product.id)),
            details: json!({ "photos_added": copies.len() }),
            ip: actor.ip,
        })
        .await?;
        lapak::notify_change(profile.user_id, Area::Products).await?;
        Ok(Ok(()))
    })
    .await;
    match saved {
        Ok(Ok(())) => view(profile.id, product.id).await,
        Ok(Err(rejection)) => {
            media::delete_now(copies.iter().flat_map(Copies::paths)).await?;
            Ok(Err(rejection))
        }
        Err(error) => {
            media::delete_now(copies.iter().flat_map(Copies::paths)).await?;
            Err(error)
        }
    }
}

/// Tersedia/Habis (E43): last write wins, no version check (one tap, SPEC #6).
pub async fn set_availability(
    profile: &SellerProfile,
    product_id: u64,
    available: bool,
    actor: Actor<'_>,
) -> laravel::Result<Outcome<ProductView>> {
    let now = laravel::now().timestamp();
    let saved = db::transaction(async |_| {
        let Some(mut product) = find_locked(profile.id, product_id).await? else {
            return Ok(Err(Rejection::NotFound));
        };
        let stock = Stock {
            track: product.track_stock,
            qty: product.stock_qty,
        };
        let available = match catalog::set_availability(stock, available) {
            Ok(available) => available,
            Err(error) => return Ok(Err(invalid(vec![error]))),
        };
        if product.is_available == available {
            return Ok(Ok(()));
        }
        let before = product.is_available;
        update!(product {
            is_available: available,
            availability_changed_at: Some(now),
            updated_by_admin_at: Some(now),
        })
        .await?;
        lapak::record(Change {
            admin_id: actor.admin_id,
            profile_id: profile.id,
            action: "product.availability",
            summary: format!("{}: {}", product.name, catalog::availability_label(available)),
            item: Some(("product_id", product.id)),
            details: json!({ "is_available": [before, available] }),
            ip: actor.ip,
        })
        .await?;
        lapak::notify_change(profile.user_id, Area::Products).await?;
        Ok(Ok(()))
    })
    .await?;
    match saved {
        Ok(()) => view(profile.id, product_id).await,
        Err(rejection) => Ok(Err(rejection)),
    }
}

/// AT2-08 Sembunyikan: alasan grup `PRODUK_SEMBUNYI`, catatan wajib untuk `LAINNYA`; push
/// `PRODUK_DISEMBUNYIKAN` (not the merged change notification).
pub async fn hide(
    profile: &SellerProfile,
    product_id: u64,
    reason_code: &str,
    note: Option<&str>,
    actor: Actor<'_>,
) -> laravel::Result<Outcome<ProductView>> {
    let (code, note) = match catalog::hide_reason(reason_code, note) {
        Ok(parsed) => parsed,
        Err(error) => return Ok(Err(invalid(vec![error]))),
    };
    if code == "LAINNYA" && note.is_none() {
        return Ok(Err(Rejection::field("note", HIDE_NOTE_REQUIRED)));
    }
    let Some(reason) = ReasonOption::query()
        .filter(ReasonOption::reason_group.eq(catalog::HIDE_REASON_GROUP))
        .filter(ReasonOption::code.eq(code))
        .filter(ReasonOption::is_active.eq(true))
        .first()
        .await?
    else {
        return Ok(Err(Rejection::field("reason_code", "Pilih alasan.")));
    };

    let now = laravel::now().timestamp();
    let saved = db::transaction(async |_| {
        let Some(mut product) = find_locked(profile.id, product_id).await? else {
            return Ok(Err(Rejection::NotFound));
        };
        update!(product {
            hidden_by_admin_at: Some(now),
            hidden_by_admin_id: Some(actor.admin_id),
            hidden_reason_code: Some(reason.code.clone()),
            hidden_note: note.map(str::to_owned),
            updated_by_admin_at: Some(now),
        })
        .await?;
        create!(Notification {
            user_id: profile.user_id,
            app: ClientApp::Merchant,
            kind: "PRODUK_DISEMBUNYIKAN",
            title: "Dagangan disembunyikan Admin",
            body: format!("{}: {}.", product.name, reason.label),
            target: Some(json!({ "screen": "SELLER_PRODUCTS", "id": product.id.to_string() })),
        })
        .await?;
        lapak::record(Change {
            admin_id: actor.admin_id,
            profile_id: profile.id,
            action: "product.hide",
            summary: format!("Menyembunyikan {}: {}", product.name, reason.label),
            item: Some(("product_id", product.id)),
            details: json!({ "reason_code": reason.code, "note": note }),
            ip: actor.ip,
        })
        .await?;
        Ok(Ok(()))
    })
    .await?;
    match saved {
        Ok(()) => view(profile.id, product_id).await,
        Err(rejection) => Ok(Err(rejection)),
    }
}

/// "Tampilkan lagi" (AT2-08).
pub async fn unhide(
    profile: &SellerProfile,
    product_id: u64,
    actor: Actor<'_>,
) -> laravel::Result<Outcome<ProductView>> {
    let now = laravel::now().timestamp();
    let saved = db::transaction(async |_| {
        let Some(mut product) = find_locked(profile.id, product_id).await? else {
            return Ok(Err(Rejection::NotFound));
        };
        if product.hidden_by_admin_at.is_none() {
            return Ok(Ok(()));
        }
        update!(product {
            hidden_by_admin_at: None,
            hidden_by_admin_id: None,
            hidden_reason_code: None,
            hidden_note: None,
            updated_by_admin_at: Some(now),
        })
        .await?;
        lapak::record(Change {
            admin_id: actor.admin_id,
            profile_id: profile.id,
            action: "product.unhide",
            summary: format!("Menampilkan lagi {}", product.name),
            item: Some(("product_id", product.id)),
            details: json!({}),
            ip: actor.ip,
        })
        .await?;
        lapak::notify_change(profile.user_id, Area::Products).await?;
        Ok(Ok(()))
    })
    .await?;
    match saved {
        Ok(()) => view(profile.id, product_id).await,
        Err(rejection) => Ok(Err(rejection)),
    }
}

/// AT2-07: soft delete; photos stay until a permanent delete (AT2-28). Returns the name.
pub async fn delete(profile: &SellerProfile, product_id: u64, actor: Actor<'_>) -> laravel::Result<Outcome<String>> {
    let now = laravel::now().timestamp();
    db::transaction(async |_| {
        let Some(mut product) = find_locked(profile.id, product_id).await? else {
            return Ok(Err(Rejection::NotFound));
        };
        let name = product.name.clone();
        update!(product {
            deleted_at: Some(now),
            updated_by_admin_at: Some(now),
        })
        .await?;
        lapak::record(Change {
            admin_id: actor.admin_id,
            profile_id: profile.id,
            action: "product.delete",
            summary: format!("Menghapus dagangan {name}"),
            item: Some(("product_id", product_id)),
            details: json!({}),
            ip: actor.ip,
        })
        .await?;
        lapak::notify_change(profile.user_id, Area::Products).await?;
        Ok(Ok(name))
    })
    .await
}

/// E45 / W13 drag order: must list every active product exactly once.
pub async fn reorder(profile: &SellerProfile, ids: &[i64], actor: Actor<'_>) -> laravel::Result<Outcome<()>> {
    db::transaction(async |_| {
        lapak::lock_profile(profile.id).await?;
        let active: Vec<i64> = active_products(profile.id)
            .await?
            .iter()
            .map(|product| product.id as i64)
            .collect();
        let orders = match catalog::reorder(&active, ids) {
            Ok(orders) => orders,
            Err(_) => return Ok(Err(Rejection::field("ids", ORDER_CHANGED_MESSAGE))),
        };
        for (id, order) in &orders {
            // Raw SQL keeps `updated_at`: an order change must not trip the open panels' version check.
            let order = *order;
            db::query!("UPDATE tbm_products SET sort_order = {order} WHERE id = {id}")
                .update()
                .await?;
        }
        lapak::record(Change {
            admin_id: actor.admin_id,
            profile_id: profile.id,
            action: "product.reorder",
            summary: "Mengubah urutan dagangan".to_owned(),
            item: None,
            details: json!({ "ids": ids }),
            ip: actor.ip,
        })
        .await?;
        lapak::notify_change(profile.user_id, Area::Products).await?;
        Ok(Ok(()))
    })
    .await
}
