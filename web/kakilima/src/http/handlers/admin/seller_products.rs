//! W13 Dagangan: list, add (quick add and panel), edit, soft delete (PLAN-02 AT2-01..08).

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::config::lapak::Lapak;
use crate::domain::catalog::HIDE_REASON_GROUP;
use crate::http::handlers::admin::sellers::{find_profile, lapak_header};
use crate::http::handlers::admin::support;
use crate::services::catalog::{self, Actor, PhotoChanges, ProductFields};
use crate::services::{lapak, sellers};

/// `<ChangeLog>` length under W13 / W15 (SPEC "Riwayat perubahan").
pub const CHANGE_LOG_LIMIT: i64 = 10;

pub async fn index(Params(id): Params<u64>) -> laravel::Result<Page> {
    let profile = find_profile(id).await?;
    let seller = lapak_header(&profile).await?;
    let products = catalog::list(profile.id).await?;
    let summary = catalog::summary(profile.id).await?;
    let limits = Lapak::current();
    let hide_reasons = support::reason_items(sellers::reason_options(HIDE_REASON_GROUP).await?);
    let change_log = lapak::change_log(profile.id, &["product."], CHANGE_LOG_LIMIT).await?;
    let notification = lapak::notify_state(profile.user_id).await?;

    Ok(inertia::render(
        "Admin/Sellers/Products",
        props! {
            seller,
            products,
            summary => json!({
                "total": products_total(&summary),
                "available": summary.available,
                "unavailable": summary.unavailable,
                "hidden_by_admin": summary.hidden_by_admin,
                "without_photo": summary.without_photo,
                "label": summary.label,
            }),
            limits => json!({ "max_products": limits.max_products, "max_photos": limits.max_photos }),
            hide_reasons,
            change_log,
            notification,
        },
    ))
}

fn products_total(summary: &crate::domain::catalog::Summary) -> usize {
    summary.available + summary.unavailable + summary.hidden_by_admin
}

#[laravel::input]
#[validate(authenticated)]
pub struct ProductForm {
    name: Option<String>,
    price: Option<String>,
    unit: Option<String>,
    description: Option<String>,
    track_stock: Option<bool>,
    stock_qty: Option<String>,
    is_available: Option<bool>,
    #[serde(default)]
    #[validate(max_items(5).message("Foto paling banyak 5."))]
    photos: Vec<UploadedFile>,
    #[serde(default)]
    remove_photo_ids: Vec<i64>,
    photo_order: Option<Vec<i64>>,
    updated_at: Option<String>,
}

impl ProductForm {
    fn fields(&self) -> ProductFields {
        ProductFields {
            name: self.name.clone(),
            // The portal input shows thousands (`15.000`); the domain wants digits only, like E40.
            price: self.price.as_deref().map(|price| price.replace(['.', ' '], "")),
            unit: self.unit.clone(),
            description: self.description.clone(),
            track_stock: self.track_stock,
            stock_qty: self.stock_qty.clone(),
            is_available: self.is_available,
        }
    }
}

fn products_url(profile_id: u64) -> String {
    format!("/admin/sellers/{profile_id}/products")
}

pub async fn store(
    Authenticated(admin): Authenticated<crate::models::Admin>,
    Params(id): Params<u64>,
    form: ValidRequest<ProductForm>,
) -> laravel::Result<Redirect> {
    let profile = find_profile(id).await?;
    let ip = support::ip(form.request());
    let uploads = support::uploads(&form.photos).await?;
    let actor = Actor {
        admin_id: admin.id,
        ip: Some(&ip),
    };
    match catalog::create(&profile, &form.fields(), &uploads, actor).await? {
        Ok(product) => {
            let total = catalog::summary(profile.id).await.map(|s| products_total(&s))?;
            support::toast(format!(
                "{} ditambahkan. {total} dari {}. Ketik dagangan berikutnya.",
                product.name,
                Lapak::current().max_products
            ))?;
            inertia::flash("created", json!({ "id": product.id, "name": product.name }))?;
            Ok(Redirect::to(products_url(profile.id)))
        }
        Err(rejection) => support::reject(rejection, catalog::NOT_FOUND_MESSAGE),
    }
}

pub async fn update(
    Authenticated(admin): Authenticated<crate::models::Admin>,
    Params((id, product_id)): Params<(u64, u64)>,
    form: ValidRequest<ProductForm>,
) -> laravel::Result<Redirect> {
    let profile = find_profile(id).await?;
    let ip = support::ip(form.request());
    let photos = PhotoChanges {
        uploads: support::uploads(&form.photos).await?,
        remove_ids: form.remove_photo_ids.clone(),
        order: form.photo_order.clone(),
    };
    let actor = Actor {
        admin_id: admin.id,
        ip: Some(&ip),
    };
    let expected = support::version(form.updated_at.as_deref());
    match catalog::update(&profile, product_id, &form.fields(), &photos, expected, actor).await? {
        Ok(product) => {
            support::toast(format!("{} disimpan.", product.name))?;
            Ok(Redirect::to(products_url(profile.id)))
        }
        Err(rejection) => support::reject(rejection, catalog::NOT_FOUND_MESSAGE),
    }
}

pub async fn destroy(
    Authenticated(admin): Authenticated<crate::models::Admin>,
    Params((id, product_id)): Params<(u64, u64)>,
    request: Request,
) -> laravel::Result<Redirect> {
    let profile = find_profile(id).await?;
    let ip = support::ip(&request);
    let actor = Actor {
        admin_id: admin.id,
        ip: Some(&ip),
    };
    match catalog::delete(&profile, product_id, actor).await? {
        Ok(name) => {
            support::toast(format!("{name} dihapus."))?;
            Ok(Redirect::to(products_url(profile.id)))
        }
        Err(rejection) => support::reject(rejection, catalog::NOT_FOUND_MESSAGE),
    }
}
