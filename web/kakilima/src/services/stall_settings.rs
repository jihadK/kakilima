//! Pengaturan lapak (PLAN-02 AT2-20..AT2-25, AT2-33, KPT-138, KPT-158, KPT-159, KPT-169).
//!
//! W15 saves everything at once: the identity (business name, owner name, category, type — Admin
//! only, no re-verification, KPT-159), delivery, contact buttons, time zone, and optionally a new
//! stall photo (private original + public copies, old files queued for deletion, AT2-28).

use laravel::db;
use laravel::model::update;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::json;

use crate::domain::browse::rupiah;
use crate::domain::media::Folder;
use crate::domain::name::{self, BUSINESS_NAME, PERSON_NAME};
use crate::domain::stall;
use crate::domain::version;
use crate::models::{Category, SellerProfile, SellerTimezone, SellerType, SellingStatus, TimezoneSource, User};
use crate::services::lapak::{self, AdminMark, Area, Change, Outcome, Rejection};
use crate::services::media::{self, Upload};

pub use crate::services::catalog::Actor;

#[derive(Debug, Clone, Serialize)]
pub struct CategoryRef {
    pub id: u64,
    pub name: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct StallPhoto {
    /// 640 px public copy (what buyers see on Detail Lapak); `None` until made.
    pub url: Option<String>,
    /// 160 px public copy.
    pub thumb_url: Option<String>,
    /// The private original, for logged-in Admins only (W05).
    pub original_url: String,
    pub changed: Option<AdminMark>,
}

/// W15 form values.
#[derive(Debug, Clone, Serialize)]
pub struct SettingsView {
    pub business_name: String,
    pub owner_name: Option<String>,
    pub category: CategoryRef,
    pub seller_type: SellerType,
    pub delivery_enabled: bool,
    pub delivery_fee: i64,
    pub delivery_radius_km: Option<f64>,
    /// `pesanan.radius_antar_default_km` (placeholder when the radius is empty).
    pub delivery_radius_default_km: f64,
    pub show_contact: bool,
    pub timezone: SellerTimezone,
    pub timezone_label: &'static str,
    pub timezone_source: TimezoneSource,
    pub stall_photo: StallPhoto,
    /// Version for the optimistic lock.
    pub updated_at: Timestamp,
}

pub async fn view(profile: &SellerProfile) -> laravel::Result<SettingsView> {
    let owner = User::find_or_fail(profile.user_id).await?;
    let category = Category::find_or_fail(profile.category_id).await?;
    let params = crate::services::browse::params().await?;
    let marks = lapak::admin_marks(profile.id, "photo", &["seller.settings_update"]).await?;
    Ok(SettingsView {
        business_name: profile.business_name.clone(),
        owner_name: owner.name,
        category: CategoryRef {
            id: category.id,
            name: category.name,
            is_active: category.is_active && category.deleted_at.is_none(),
        },
        seller_type: profile.seller_type,
        delivery_enabled: profile.delivery_enabled,
        delivery_fee: profile.delivery_fee.to_i64().unwrap_or_default(),
        delivery_radius_km: profile.delivery_radius_km.as_ref().and_then(Decimal::to_f64),
        delivery_radius_default_km: params.delivery_radius_default_km,
        show_contact: profile.show_contact,
        timezone: profile.timezone,
        timezone_label: crate::http::handlers::admin::support::zone(profile.timezone).label(),
        timezone_source: profile.timezone_source,
        stall_photo: StallPhoto {
            url: media::url(profile.stall_photo_public_path.as_deref()).await?,
            thumb_url: media::url(profile.stall_photo_thumb_path.as_deref()).await?,
            original_url: format!("/admin/sellers/{}/stall-photo", profile.id),
            changed: marks.get(&1).cloned(),
        },
        updated_at: profile.settings_updated_at,
    })
}

/// W15 "Simpan Perubahan" as received.
#[derive(Debug, Clone)]
pub struct SettingsFields {
    pub business_name: String,
    pub owner_name: String,
    pub category_id: u64,
    pub seller_type: SellerType,
    pub delivery_enabled: bool,
    pub delivery_fee: Option<i64>,
    pub delivery_radius_km: Option<f64>,
    pub show_contact: bool,
    pub timezone: SellerTimezone,
    /// `OTOMATIS` = "Kembalikan ke otomatis" (KPT-169): the zone is recomputed at the next
    /// Mulai Jualan (AT2-33); `ADMIN` = the zone chosen here is kept.
    pub timezone_source: TimezoneSource,
    pub stall_photo: Option<Upload>,
}

struct Checked {
    business_name: String,
    owner_name: String,
    fee: Decimal,
    radius: Option<Decimal>,
}

async fn check(
    profile: &SellerProfile,
    fields: &SettingsFields,
) -> laravel::Result<Result<Checked, Vec<(String, String)>>> {
    let mut errors: Vec<(String, String)> = Vec::new();
    let business_name = name::normalize(&fields.business_name, BUSINESS_NAME).unwrap_or_else(|_| {
        errors.push(("business_name".into(), "Nama usaha 2–60 huruf.".into()));
        String::new()
    });
    let owner_name = name::normalize(&fields.owner_name, PERSON_NAME).unwrap_or_else(|_| {
        errors.push(("owner_name".into(), "Nama pemilik 2–60 huruf.".into()));
        String::new()
    });
    if fields.category_id != profile.category_id {
        match Category::query()
            .filter(Category::id.eq(fields.category_id))
            .filter(Category::deleted_at.is_null())
            .first()
            .await?
        {
            Some(category) if category.is_active => {}
            Some(_) => errors.push((
                "category_id".into(),
                "Kategori ini sudah tidak aktif. Pilih kategori lain.".into(),
            )),
            None => errors.push(("category_id".into(), "Pilih kategori.".into())),
        }
    }
    // AT2-20: with delivery off the stored fee and radius stay as they were.
    let (fee, radius) = if fields.delivery_enabled {
        let fee = match stall::check_fee(fields.delivery_fee.unwrap_or(0)) {
            Ok(fee) => Decimal::from(fee),
            Err(error) => {
                errors.push((error.field().into(), error.message().into()));
                Decimal::from(0)
            }
        };
        let radius = match stall::check_radius(fields.delivery_radius_km) {
            Ok(radius) => radius.map(|km| format!("{km:.1}").parse::<Decimal>().unwrap_or_default()),
            Err(error) => {
                errors.push((error.field().into(), error.message().into()));
                None
            }
        };
        (fee, radius)
    } else {
        (profile.delivery_fee.clone(), profile.delivery_radius_km.clone())
    };
    Ok(if errors.is_empty() {
        Ok(Checked {
            business_name,
            owner_name,
            fee,
            radius,
        })
    } else {
        Err(errors)
    })
}

fn code<T: Serialize>(value: &T) -> serde_json::Value {
    serde_json::to_value(value).unwrap_or_default()
}

/// W15 "Simpan". `Ok(Ok(false))` = nothing differed, so nothing was written (BUG-015).
pub async fn update(
    profile: &SellerProfile,
    fields: &SettingsFields,
    expected: Option<Timestamp>,
    actor: Actor<'_>,
) -> laravel::Result<Outcome<bool>> {
    // `settings_updated_at`, not `updated_at`: sessions and status changes also touch the row.
    if version::check(expected, profile.settings_updated_at).is_err() {
        return Ok(Err(Rejection::changed()));
    }
    let checked = match check(profile, fields).await? {
        Ok(checked) => checked,
        Err(errors) => return Ok(Err(Rejection::Invalid(errors))),
    };

    let mut photo = None;
    if let Some(upload) = &fields.stall_photo {
        let original = match media::store_private_original("sellers/stall", &upload.bytes).await? {
            Ok(path) => path,
            Err(error) => return Ok(Err(Rejection::field("stall_photo", error.message(&upload.name)))),
        };
        match media::store_copies(Folder::Stall, upload.bytes.clone()).await? {
            Ok(copies) => photo = Some((original, copies)),
            Err(error) => {
                laravel::storage::disk(crate::services::images::PRIVATE_DISK)?
                    .delete(&original)
                    .await?;
                return Ok(Err(Rejection::field("stall_photo", error.message(&upload.name))));
            }
        }
    }

    let saved = db::transaction(async |_| {
        let Some(mut locked) = SellerProfile::query()
            .filter(SellerProfile::id.eq(profile.id))
            .filter(SellerProfile::deleted_at.is_null())
            .lock_for_update()
            .first()
            .await?
        else {
            return Ok(Err(Rejection::NotFound));
        };
        if locked.settings_updated_at != profile.settings_updated_at {
            return Ok(Err(Rejection::changed()));
        }
        let owner = User::find_or_fail(locked.user_id).await?;
        let old_category = Category::find_or_fail(locked.category_id).await?;
        let new_category = Category::find_or_fail(fields.category_id).await?;

        let identity_before = json!({
            "business_name": locked.business_name,
            "owner_name": owner.name,
            "category": old_category.name,
            "seller_type": code(&locked.seller_type),
        });
        let identity_after = json!({
            "business_name": checked.business_name,
            "owner_name": checked.owner_name,
            "category": new_category.name,
            "seller_type": code(&fields.seller_type),
        });
        let settings_before = json!({
            "delivery_enabled": locked.delivery_enabled,
            "delivery_fee": locked.delivery_fee.to_i64(),
            "delivery_radius_km": locked.delivery_radius_km.as_ref().and_then(Decimal::to_f64),
            "show_contact": locked.show_contact,
            "timezone": code(&locked.timezone),
            "timezone_source": code(&locked.timezone_source),
        });

        let (timezone, timezone_source) = match fields.timezone_source {
            TimezoneSource::Otomatis => (locked.timezone, TimezoneSource::Otomatis),
            TimezoneSource::Admin
                if fields.timezone != locked.timezone || locked.timezone_source == TimezoneSource::Admin =>
            {
                (fields.timezone, TimezoneSource::Admin)
            }
            TimezoneSource::Admin => (locked.timezone, locked.timezone_source),
        };
        let running = locked.selling_status != SellingStatus::Offline;
        let delivery_now = stall::delivery_now_after_settings(
            running,
            locked.delivery_enabled,
            fields.delivery_enabled,
            locked.delivery_available_now,
        );
        let old_photo = [
            locked.stall_photo_path.clone(),
            locked.stall_photo_public_path.clone().unwrap_or_default(),
            locked.stall_photo_thumb_path.clone().unwrap_or_default(),
        ];
        let (stall_photo_path, public_path, thumb_path) = match &photo {
            Some((original, copies)) => (
                original.clone(),
                Some(copies.medium.clone()),
                Some(copies.small.clone()),
            ),
            None => (
                locked.stall_photo_path.clone(),
                locked.stall_photo_public_path.clone(),
                locked.stall_photo_thumb_path.clone(),
            ),
        };

        let settings_after = json!({
            "delivery_enabled": fields.delivery_enabled,
            "delivery_fee": checked.fee.to_i64(),
            "delivery_radius_km": checked.radius.as_ref().and_then(Decimal::to_f64),
            "show_contact": fields.show_contact,
            "timezone": code(&timezone),
            "timezone_source": code(&timezone_source),
        });

        // BUG-015: an unchanged form writes nothing (no audit, version bump, or notification).
        if identity_before == identity_after && settings_before == settings_after && photo.is_none() {
            return Ok(Ok(None));
        }
        update!(locked {
            business_name: checked.business_name.clone(),
            category_id: fields.category_id,
            seller_type: fields.seller_type,
            delivery_enabled: fields.delivery_enabled,
            delivery_fee: checked.fee.clone(),
            delivery_radius_km: checked.radius.clone(),
            delivery_available_now: delivery_now,
            show_contact: fields.show_contact,
            timezone: timezone,
            timezone_source: timezone_source,
            stall_photo_path: stall_photo_path,
            stall_photo_public_path: public_path,
            stall_photo_thumb_path: thumb_path,
        })
        .await?;
        if owner.name.as_deref() != Some(checked.owner_name.as_str()) {
            update!(User::query().filter(User::id.eq(owner.id)) { name: Some(checked.owner_name.clone()) }).await?;
        }

        let mut changed = false;
        if identity_before != identity_after {
            changed = true;
            let summary = if identity_before["business_name"] != identity_after["business_name"] {
                format!(
                    "Mengubah nama usaha {} → {}",
                    identity_before["business_name"].as_str().unwrap_or_default(),
                    checked.business_name
                )
            } else {
                "Mengubah identitas lapak".to_owned()
            };
            lapak::record(Change {
                admin_id: actor.admin_id,
                profile_id: profile.id,
                action: "seller.profile_update",
                summary,
                item: None,
                details: json!({ "before": identity_before, "after": identity_after }),
                ip: actor.ip,
            })
            .await?;
        }
        if settings_before != settings_after || photo.is_some() {
            changed = true;
            let mut parts = Vec::new();
            if settings_before["delivery_enabled"] != settings_after["delivery_enabled"] {
                parts.push(if fields.delivery_enabled {
                    "Melayani antar: nyala".to_owned()
                } else {
                    "Melayani antar: mati".to_owned()
                });
            }
            if settings_before["delivery_fee"] != settings_after["delivery_fee"] {
                parts.push(format!("ongkir {}", rupiah(checked.fee.to_i64().unwrap_or_default())));
            }
            if settings_before["delivery_radius_km"] != settings_after["delivery_radius_km"] {
                parts.push("radius antar".to_owned());
            }
            if settings_before["show_contact"] != settings_after["show_contact"] {
                parts.push(if fields.show_contact {
                    "tombol telepon & WA: tampil".to_owned()
                } else {
                    "tombol telepon & WA: sembunyi".to_owned()
                });
            }
            if settings_before["timezone"] != settings_after["timezone"]
                || settings_before["timezone_source"] != settings_after["timezone_source"]
            {
                parts.push(match timezone_source {
                    TimezoneSource::Otomatis => "zona waktu: otomatis".to_owned(),
                    TimezoneSource::Admin => format!(
                        "zona waktu: {}",
                        crate::http::handlers::admin::support::zone(timezone).label()
                    ),
                });
            }
            if photo.is_some() {
                parts.push("foto lapak diganti".to_owned());
            }
            let mut details = json!({ "before": settings_before, "after": settings_after });
            if photo.is_some() {
                // `photo: 1` lets `admin_marks` find the latest photo change (W15 "Diganti …").
                details["photo"] = json!(1);
            }
            lapak::record(Change {
                admin_id: actor.admin_id,
                profile_id: profile.id,
                action: "seller.settings_update",
                summary: format!("Pengaturan: {}", parts.join(", ")),
                item: None,
                details,
                ip: actor.ip,
            })
            .await?;
        }
        if changed {
            let id = i64::try_from(profile.id).unwrap_or_default();
            let now = laravel::now().timestamp();
            db::query!("UPDATE tbm_seller_profiles SET settings_updated_at = {now} WHERE id = {id}")
                .update()
                .await?;
            lapak::notify_change(profile.user_id, Area::Settings).await?;
        }
        Ok(Ok(Some(old_photo)))
    })
    .await;

    match saved {
        Ok(Ok(None)) => Ok(Ok(false)),
        Ok(Ok(Some(old_photo))) => {
            if photo.is_some() {
                let [original, medium, small] = old_photo;
                let public = [medium, small].into_iter().filter(|path| !path.is_empty()).collect();
                media::delete_later(public, vec![original]).await?;
            }
            Ok(Ok(true))
        }
        Ok(Err(rejection)) => {
            discard(photo.as_ref()).await?;
            Ok(Err(rejection))
        }
        Err(error) => {
            discard(photo.as_ref()).await?;
            Err(error)
        }
    }
}

async fn discard(photo: Option<&(String, media::Copies)>) -> laravel::Result<()> {
    if let Some((original, copies)) = photo {
        laravel::storage::disk(crate::services::images::PRIVATE_DISK)?
            .delete(original)
            .await?;
        media::delete_now(copies.paths()).await?;
    }
    Ok(())
}

/// AT2-25 for W04 registration and `media:buat-salinan`: makes the public copies of the stall's
/// existing private original. `Ok(false)` = the original could not be read (logged by the caller).
pub async fn make_public_copies(profile: &SellerProfile) -> laravel::Result<bool> {
    let bytes = laravel::storage::disk(crate::services::images::PRIVATE_DISK)?
        .get(&profile.stall_photo_path)
        .await?;
    let copies = match media::store_copies(Folder::Stall, bytes.to_vec()).await? {
        Ok(copies) => copies,
        Err(_) => return Ok(false),
    };
    let id = i64::try_from(profile.id).unwrap_or_default();
    let (medium, small) = (copies.medium.clone(), copies.small.clone());
    let rows = db::query!(
        "UPDATE tbm_seller_profiles SET stall_photo_public_path = {medium}, stall_photo_thumb_path = {small}
         WHERE id = {id} AND stall_photo_public_path IS NULL"
    )
    .update()
    .await?;
    if rows == 0 {
        media::delete_now(copies.paths()).await?;
    }
    Ok(true)
}
