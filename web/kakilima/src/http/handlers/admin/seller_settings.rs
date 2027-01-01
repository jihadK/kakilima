//! W15 Pengaturan lapak: identity (Admin only, KPT-138/159), photo, delivery, contact, zone.

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::http::handlers::admin::seller_products::CHANGE_LOG_LIMIT;
use crate::http::handlers::admin::sellers::{find_profile, lapak_header};
use crate::http::handlers::admin::support;
use crate::models::{Admin, SellerTimezone, SellerType, TimezoneSource};
use crate::services::stall_settings::{self, Actor, SettingsFields};
use crate::services::{lapak, sellers};

pub const NOT_FOUND_MESSAGE: &str = "Lapak ini sudah dihapus.";

pub async fn show(Params(id): Params<u64>) -> laravel::Result<Page> {
    let profile = find_profile(id).await?;
    let seller = lapak_header(&profile).await?;
    let settings = stall_settings::view(&profile).await?;
    let categories = sellers::active_categories()
        .await?
        .into_iter()
        .map(|category| json!({ "id": category.id, "name": category.name }))
        .collect::<Vec<_>>();
    let change_log = lapak::change_log(profile.id, &["seller.settings", "seller.profile"], CHANGE_LOG_LIMIT).await?;
    let notification = lapak::notify_state(profile.user_id).await?;

    Ok(inertia::render(
        "Admin/Sellers/Settings",
        props! { seller, settings, categories, change_log, notification },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct SettingsForm {
    #[validate(max_length(200))]
    #[serde(default)]
    business_name: String,
    #[validate(max_length(200))]
    #[serde(default)]
    owner_name: String,
    #[validate(required.message("Pilih kategori."))]
    category_id: Option<u64>,
    #[validate(
        required.message("Pilih tipe lapak."),
        one_of([SellerType::Keliling, SellerType::Mangkal, SellerType::Keduanya]).message("Pilih tipe lapak.")
    )]
    seller_type: Option<SellerType>,
    #[serde(default)]
    delivery_enabled: bool,
    delivery_fee: Option<i64>,
    delivery_radius_km: Option<f64>,
    #[serde(default)]
    show_contact: bool,
    #[validate(
        required.message("Pilih zona waktu."),
        one_of([SellerTimezone::Wib, SellerTimezone::Wita, SellerTimezone::Wit]).message("Pilih zona waktu.")
    )]
    timezone: Option<SellerTimezone>,
    #[validate(one_of([TimezoneSource::Otomatis, TimezoneSource::Admin]))]
    timezone_source: Option<TimezoneSource>,
    stall_photo: Option<UploadedFile>,
    updated_at: Option<String>,
}

pub async fn update(
    Authenticated(admin): Authenticated<Admin>,
    Params(id): Params<u64>,
    form: ValidRequest<SettingsForm>,
) -> laravel::Result<Redirect> {
    let profile = find_profile(id).await?;
    let ip = support::ip(form.request());
    let stall_photo = match &form.stall_photo {
        Some(file) => Some(support::upload(file).await?),
        None => None,
    };
    let fields = SettingsFields {
        business_name: form.business_name.clone(),
        owner_name: form.owner_name.clone(),
        category_id: form.category_id.unwrap_or_default(),
        seller_type: form.seller_type.unwrap_or(profile.seller_type),
        delivery_enabled: form.delivery_enabled,
        delivery_fee: form.delivery_fee,
        delivery_radius_km: form.delivery_radius_km,
        show_contact: form.show_contact,
        timezone: form.timezone.unwrap_or(profile.timezone),
        timezone_source: form.timezone_source.unwrap_or(TimezoneSource::Admin),
        stall_photo,
    };
    let actor = Actor {
        admin_id: admin.id,
        ip: Some(&ip),
    };
    let expected = support::version(form.updated_at.as_deref());
    match stall_settings::update(&profile, &fields, expected, actor).await? {
        Ok(()) => {
            support::toast(format!(
                "Pengaturan lapak disimpan. Pedagang diberi tahu dalam {} menit.",
                crate::config::lapak::Lapak::current().admin_change_notify_minutes
            ))?;
            Ok(Redirect::to(format!("/admin/sellers/{}/settings", profile.id)))
        }
        Err(rejection) => support::reject(rejection, NOT_FOUND_MESSAGE),
    }
}
