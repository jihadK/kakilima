//! W03 list, W04 register (V1), W05 detail.

use laravel::auth::Authenticated;
use laravel::config::Section;
use laravel::db::{self, col};
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{InvalidInput, ValidRequest};
use serde::Serialize;
use serde_json::json;

use crate::config::portal::Portal;
use crate::domain::name::{self, BUSINESS_NAME, PERSON_NAME};
use crate::domain::phone::Phone;
use crate::domain::seller as rules;
use crate::http::handlers::admin::support;
use crate::models::{
    Admin, Category, SellerProfile, SellerSpot, SellerTimezone, SellerType, Setting, TimezoneSource, User,
    VerificationStatus,
};
use crate::services::images;
use crate::services::sellers::{self, NewSeller, NewSpot, PhoneOwner};

pub const PER_PAGE: u64 = 20;

#[laravel::query]
#[derive(Serialize)]
pub struct SellerFilters {
    #[validate(max_length(60))]
    q: Option<String>,
    #[validate(one_of(["MENUNGGU_VERIFIKASI", "TERVERIFIKASI", "DITOLAK", "NONAKTIF"]))]
    status: Option<String>,
    category: Option<u64>,
    #[validate(one_of(["KELILING", "MANGKAL", "KEDUANYA"]))]
    seller_type: Option<String>,
    #[validate(one_of(["ADMIN", "MANDIRI"]))]
    channel: Option<String>,
    /// PLAN-02b W03: `aktif` = BERJUALAN or ISTIRAHAT, `tidak` = OFFLINE.
    #[validate(one_of(["aktif", "tidak"]))]
    selling: Option<String>,
    /// KPT-166: `kosong` = verified stalls without an active product.
    #[validate(one_of(["kosong"]))]
    products: Option<String>,
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct SellerRow {
    id: i64,
    business_name: String,
    owner_name: Option<String>,
    phone: String,
    category_name: String,
    seller_type: String,
    registration_channel: String,
    verification_status: String,
    created_at: Timestamp,
    timezone: String,
    spot_name: Option<String>,
    selling_status: String,
    selling_mode: Option<String>,
    product_count: i64,
}

#[derive(Debug, Serialize)]
pub struct SellerItem {
    #[serde(flatten)]
    row: SellerRow,
    phone_display: String,
}

/// Turns "0812 3456" into the stored `+62812…` prefix so a local number finds E.164 rows.
pub fn phone_term(q: &str) -> Option<String> {
    let digits: String = q.chars().filter(char::is_ascii_digit).collect();
    if digits.len() < 4 || digits.len() * 2 < q.trim().len() {
        return None;
    }
    Some(if let Some(rest) = digits.strip_prefix('0') {
        format!("+62{rest}")
    } else if digits.starts_with("62") {
        format!("+{digits}")
    } else {
        digits
    })
}

pub async fn index(Query(filters): Query<SellerFilters>) -> laravel::Result<Page> {
    let q = filters.q.as_deref().map(str::trim).filter(|q| !q.is_empty());
    let phone = q.and_then(phone_term);

    let sellers = db::table("tbm_seller_profiles as s")
        .join("tbm_users as u", col("u.id").eq(col("s.user_id")))
        .join("tbm_categories as c", col("c.id").eq(col("s.category_id")))
        .left_join(
            "tbr_seller_live_positions as lp",
            col("lp.seller_profile_id").eq(col("s.id")),
        )
        .left_join(
            "tbm_seller_spots as sp",
            col("sp.seller_profile_id").eq(col("s.id"))
                & col("sp.is_primary").eq(true)
                & col("sp.deleted_at").is_null(),
        )
        .select([
            "s.id",
            "s.business_name",
            "u.name as owner_name",
            "u.phone",
            "c.name as category_name",
            "s.seller_type",
            "s.registration_channel",
            "s.verification_status",
            "s.created_at",
            "s.timezone",
            "sp.name as spot_name",
            "s.selling_status",
            "lp.selling_mode",
        ])
        .add_select([db::raw!(
            "(SELECT count(*) FROM tbm_products pr WHERE pr.seller_profile_id = s.id AND pr.deleted_at IS NULL)"
        )
        .alias("product_count")])
        .filter(col("s.deleted_at").is_null())
        .filter(db::any_present([
            col("s.business_name").contains_if_some(q),
            col("u.name").contains_if_some(q),
            col("u.phone").contains_if_some(phone.as_deref()),
        ]))
        .filter(col("s.verification_status").eq_if_some(filters.status.as_deref()))
        .filter(col("s.category_id").eq_if_some(filters.category))
        .filter(col("s.seller_type").eq_if_some(filters.seller_type.as_deref()))
        .filter(col("s.registration_channel").eq_if_some(filters.channel.as_deref()))
        .filter(selling_filter(filters.selling.as_deref()))
        .filter(products_filter(filters.products.as_deref()))
        .order_by(col("s.created_at").desc())
        .order_by(col("s.id").desc())
        .paginate::<SellerRow>(PER_PAGE)
        .await?
        .with_query_string()
        .map(|row| SellerItem {
            phone_display: support::phone_display(&row.phone),
            row,
        });

    let selling_count = db::query!(
        "SELECT count(*) FROM tbm_seller_profiles
         WHERE deleted_at IS NULL AND selling_status IN ('BERJUALAN', 'ISTIRAHAT')"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    let categories = Category::query()
        .filter(Category::deleted_at.is_null())
        .order_by(Category::sort_order)
        .order_by(Category::name)
        .get()
        .await?
        .into_iter()
        .map(|category| json!({ "id": category.id, "name": category.name }))
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Admin/Sellers/Index",
        props! { sellers, filters, categories, selling_count },
    ))
}

async fn radius_default() -> laravel::Result<serde_json::Value> {
    Ok(Setting::query()
        .filter(Setting::code.eq("pesanan.radius_antar_default_km"))
        .first()
        .await?
        .map_or(json!(2), |setting| setting.value))
}

pub async fn create() -> laravel::Result<Page> {
    let categories = sellers::active_categories()
        .await?
        .into_iter()
        .map(|category| json!({ "id": category.id, "name": category.name }))
        .collect::<Vec<_>>();
    let radius_default = radius_default().await?;

    Ok(inertia::render(
        "Admin/Sellers/Create",
        props! { categories, radius_default },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct RegisterSeller {
    #[validate(required, max_length(20), label = "nomor HP")]
    phone: String,
    #[validate(required, max_length(80), label = "nama pemilik")]
    owner_name: String,
    #[validate(required, max_length(80), label = "nama usaha")]
    business_name: String,
    #[validate(required, label = "kategori")]
    category_id: u64,
    #[validate(required, one_of([SellerType::Keliling, SellerType::Mangkal, SellerType::Keduanya]), label = "tipe")]
    seller_type: SellerType,
    #[validate(
        required.message("Foto lapak wajib diisi."),
        mimes("jpg", "png").message("Foto harus JPG atau PNG."),
        max_kilobytes(5120).message("Ukuran foto maksimal 5 MB."),
        label = "foto lapak"
    )]
    stall_photo: Option<UploadedFile>,
    #[validate(
        mimes("jpg", "png").message("Foto harus JPG atau PNG."),
        max_kilobytes(5120).message("Ukuran foto maksimal 5 MB."),
        label = "foto KTP"
    )]
    ktp_photo: Option<UploadedFile>,
    #[validate(max_length(60), label = "nama tempat")]
    spot_name: Option<String>,
    spot_lat: Option<f64>,
    spot_lng: Option<f64>,
    #[serde(default)]
    delivery_enabled: bool,
    #[validate(max_value(1_000_000), label = "ongkir")]
    delivery_fee: Option<u32>,
    delivery_radius_km: Option<f64>,
    #[validate(required, one_of([SellerTimezone::Wib, SellerTimezone::Wita, SellerTimezone::Wit]), label = "zona waktu")]
    timezone: SellerTimezone,
    #[serde(default)]
    timezone_manual: bool,
    #[serde(default)]
    show_contact: bool,
}

/// Field checks the declarative rules cannot express, using the domain rules (AT-02, §6.3).
async fn check_registration(form: &RegisterSeller, errors: &mut InvalidInput) -> laravel::Result<Option<Phone>> {
    let phone = match Phone::parse(&form.phone) {
        Ok(phone) => Some(phone),
        Err(error) => {
            errors.add("phone", error.message());
            None
        }
    };
    if name::normalize(&form.owner_name, PERSON_NAME).is_err() {
        errors.add("owner_name", "Nama pemilik 2–60 karakter.");
    }
    if name::normalize(&form.business_name, BUSINESS_NAME).is_err() {
        errors.add("business_name", "Nama usaha 2–60 karakter.");
    }
    let category_ok = Category::query()
        .filter(Category::id.eq(form.category_id))
        .filter(Category::is_active.eq(true))
        .filter(Category::deleted_at.is_null())
        .exists()
        .await?;
    if !category_ok {
        errors.add("category_id", "Pilih kategori.");
    }
    match (form.spot_lat, form.spot_lng) {
        (None, None) => {}
        (Some(lat), Some(lng)) if (-11.5..=6.5).contains(&lat) && (94.0..=141.5).contains(&lng) => {}
        _ => {
            errors.add(
                "spot_lat",
                "Titik mangkal harus di wilayah Indonesia (lintang & bujur).",
            );
        }
    }
    if form.delivery_enabled
        && let Some(radius) = form.delivery_radius_km
        && !(0.1..=50.0).contains(&radius)
    {
        errors.add("delivery_radius_km", "Radius antar antara 0,1 dan 50 km.");
    }
    Ok(phone)
}

fn decimal(value: f64, places: usize) -> laravel::Result<Decimal> {
    format!("{value:.places$}")
        .parse::<Decimal>()
        .map_err(|error| laravel::Error::msg(error.to_string()))
}

async fn store_photo(
    file: &UploadedFile,
    directory: &str,
    field: &str,
) -> laravel::Result<Result<String, InvalidInput>> {
    let bytes = file.bytes().await?;
    let Some((kind, clean)) = images::strip_metadata(&bytes) else {
        let mut errors = InvalidInput::new();
        errors.add(field, "File foto rusak atau bukan JPG/PNG.");
        return Ok(Err(errors));
    };
    Ok(Ok(images::store_private(directory, kind, &clean).await?))
}

pub async fn store(
    Authenticated(admin): Authenticated<Admin>,
    form: ValidRequest<RegisterSeller>,
) -> laravel::Result<Redirect> {
    let mut errors = InvalidInput::new();
    let phone = check_registration(&form, &mut errors).await?;
    if !errors.is_empty() {
        return Err(errors.into());
    }
    let Some(phone) = phone else {
        return Err(errors.into());
    };

    if let PhoneOwner::Seller { .. } | PhoneOwner::Buyer { deactivated: true, .. } =
        sellers::phone_owner(&phone).await?
    {
        let mut errors = InvalidInput::new();
        errors.add(
            "phone",
            "Nomor ini tidak bisa didaftarkan. Periksa pesan di bawah isian nomor.",
        );
        return Err(errors.into());
    }

    let Some(stall) = form.stall_photo.as_ref() else {
        let mut errors = InvalidInput::new();
        errors.add("stall_photo", "Foto lapak wajib diisi.");
        return Err(errors.into());
    };
    let stall_photo_path = match store_photo(stall, "sellers/stall", "stall_photo").await? {
        Ok(path) => path,
        Err(errors) => return Err(errors.into()),
    };
    let ktp_photo_path = match form.ktp_photo.as_ref() {
        Some(file) => match store_photo(file, "sellers/ktp", "ktp_photo").await? {
            Ok(path) => Some(path),
            Err(errors) => return Err(errors.into()),
        },
        None => None,
    };

    let spot = match (form.spot_lat, form.spot_lng) {
        (Some(lat), Some(lng)) => Some((lat, lng)),
        _ => None,
    };
    let (timezone, timezone_source) = match (form.timezone_manual, spot) {
        (true, _) => (form.timezone, TimezoneSource::Admin),
        (false, Some((lat, lng))) => (sellers::timezone_near(lat, lng).await?, TimezoneSource::Otomatis),
        (false, None) => (SellerTimezone::Wib, TimezoneSource::Otomatis),
    };

    let spot = match spot {
        Some((lat, lng)) => Some(NewSpot {
            name: form
                .spot_name
                .as_deref()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .unwrap_or("Titik mangkal utama")
                .to_owned(),
            lat: decimal(lat, 7)?,
            lng: decimal(lng, 7)?,
        }),
        None => None,
    };

    // U25: an empty radius stays null so the stall follows `pesanan.radius_antar_default_km`.
    let delivery_radius_km = match form.delivery_radius_km {
        Some(radius) if form.delivery_enabled => Some(decimal(radius, 1)?),
        _ => None,
    };

    let input = NewSeller {
        phone: phone.clone(),
        owner_name: name::normalize(&form.owner_name, PERSON_NAME).unwrap_or_default(),
        business_name: name::normalize(&form.business_name, BUSINESS_NAME).unwrap_or_default(),
        category_id: form.category_id,
        seller_type: form.seller_type,
        stall_photo_path,
        ktp_photo_path,
        spot,
        delivery_enabled: form.delivery_enabled,
        delivery_fee: Decimal::from(if form.delivery_enabled {
            form.delivery_fee.unwrap_or(0)
        } else {
            0
        }),
        delivery_radius_km,
        timezone,
        timezone_source,
        show_contact: form.show_contact,
    };

    let ip = support::ip(form.request());
    let profile = match sellers::register_by_admin(input, admin.id, Some(&ip)).await? {
        Ok(profile) => profile,
        Err(_) => {
            let mut errors = InvalidInput::new();
            errors.add("phone", "Nomor ini sudah terdaftar sebagai pedagang.");
            return Err(errors.into());
        }
    };

    // AT2-25: buyers only ever see the public copies. A failure here is not fatal: the stall stays
    // without a public photo until `media:buat-salinan` runs.
    if !matches!(
        crate::services::stall_settings::make_public_copies(&profile).await,
        Ok(true)
    ) {
        tracing::warn!(seller_profile_id = profile.id, "stall photo copies not made");
    }

    Ok(Redirect::to(format!("/admin/sellers/{}/registered", profile.id)))
}

/// Contact number shown in the §8.1 message (`kontak.wa_admin`).
pub async fn admin_contact() -> laravel::Result<Option<String>> {
    Ok(Setting::query()
        .filter(Setting::code.eq("kontak.wa_admin"))
        .first()
        .await?
        .and_then(|setting| setting.value.as_str().map(str::to_owned)))
}

pub async fn find_profile(id: u64) -> laravel::Result<SellerProfile> {
    SellerProfile::query()
        .filter(SellerProfile::id.eq(id))
        .filter(SellerProfile::deleted_at.is_null())
        .first()
        .await?
        .or_abort(404)
}

/// The WhatsApp message and link for a profile (W04 success, W05 button).
pub async fn whatsapp_for(
    profile: &SellerProfile,
    owner: &User,
    portal: &Portal,
) -> laravel::Result<serde_json::Value> {
    let Ok(phone) = Phone::parse(&owner.phone) else {
        return Ok(serde_json::Value::Null);
    };
    let contact = admin_contact().await?;
    let message = sellers::whatsapp_message(
        owner.name.as_deref().unwrap_or("Pedagang"),
        &profile.business_name,
        &phone,
        &portal.play_store_merchant_url,
        contact.as_deref(),
    );
    let url = sellers::whatsapp_url(&phone, &message);
    Ok(json!({ "message": message, "url": url }))
}

#[derive(Debug, Serialize, db::FromRow)]
struct HistoryRow {
    from_status: Option<String>,
    to_status: String,
    transition_code: String,
    actor_type: String,
    actor_name: Option<String>,
    reason_code: Option<String>,
    reason_label: Option<String>,
    note: Option<String>,
    created_at: Timestamp,
}

pub async fn history(profile_id: u64) -> laravel::Result<Vec<serde_json::Value>> {
    let id = i64::try_from(profile_id).unwrap_or_default();
    let rows = db::query!(
        "SELECT h.from_status, h.to_status, h.transition_code, h.actor_type,
                a.name AS actor_name, h.reason_code, r.label AS reason_label, h.note, h.created_at
         FROM tbh_seller_verification_histories h
         LEFT JOIN tbm_admins a ON h.actor_type = 'ADMIN' AND a.id = h.actor_id
         LEFT JOIN tbm_reason_options r ON r.code = h.reason_code
              AND r.reason_group = CASE h.transition_code WHEN 'V4' THEN 'VERIFIKASI_TOLAK' WHEN 'V6' THEN 'PEDAGANG_NONAKTIF' END
         WHERE h.seller_profile_id = {id}
         ORDER BY h.created_at DESC, h.id DESC"
    )
    .select_as::<HistoryRow>()
    .await?;
    Ok(rows.into_iter().map(|row| json!(row)).collect())
}

#[derive(Debug, Serialize, db::FromRow)]
struct AuditRow {
    action: String,
    actor_type: String,
    actor_name: Option<String>,
    changes: Option<serde_json::Value>,
    created_at: Timestamp,
}

async fn audit_trail(profile_id: u64, user_id: u64) -> laravel::Result<Vec<AuditRow>> {
    let profile_id = i64::try_from(profile_id).unwrap_or_default();
    let user_id = i64::try_from(user_id).unwrap_or_default();
    db::query!(
        "SELECT a.action, a.actor_type, ad.name AS actor_name, a.changes, a.created_at
         FROM tbh_audit_logs a
         LEFT JOIN tbm_admins ad ON a.actor_type = 'ADMIN' AND ad.id = a.actor_id
         WHERE (a.subject_type = 'seller_profile' AND a.subject_id = {profile_id})
            OR (a.subject_type = 'user' AND a.subject_id = {user_id})
         ORDER BY a.created_at DESC, a.id DESC
         LIMIT 50"
    )
    .select_as::<AuditRow>()
    .await
}

async fn status_reason_label(profile: &SellerProfile) -> laravel::Result<Option<String>> {
    let group = match profile.verification_status {
        VerificationStatus::Ditolak => "VERIFIKASI_TOLAK",
        VerificationStatus::Nonaktif => "PEDAGANG_NONAKTIF",
        _ => return Ok(None),
    };
    match &profile.status_reason_code {
        Some(code) => Ok(Some(sellers::reason_label(group, code).await?)),
        None => Ok(None),
    }
}

/// Everything W05 / W06 review show about a profile. Times are shown in the stall's zone.
pub async fn profile_props(profile: &SellerProfile, portal: &Portal) -> laravel::Result<serde_json::Value> {
    let owner = User::find_or_fail(profile.user_id).await?;
    let category = Category::find_or_fail(profile.category_id).await?;
    let spot = SellerSpot::query()
        .filter(SellerSpot::seller_profile_id.eq(profile.id))
        .filter(SellerSpot::deleted_at.is_null())
        .order_by(SellerSpot::is_primary.desc())
        .order_by(SellerSpot::id)
        .first()
        .await?;
    let created_by = match profile.created_by_admin_id {
        Some(id) => Admin::find(id).await?.map(|admin| admin.name),
        None => None,
    };
    let whatsapp = whatsapp_for(profile, &owner, portal).await?;
    let status_label = status_reason_label(profile).await?;

    Ok(json!({
        "id": profile.id,
        "business_name": profile.business_name,
        "status": profile.verification_status,
        "status_label": rules::VerificationStatus::label(sellers::to_rules(profile.verification_status)),
        "status_reason_code": profile.status_reason_code,
        "status_reason_label": status_label,
        "status_note": profile.status_note,
        "registration_channel": profile.registration_channel,
        "seller_type": profile.seller_type,
        "category": { "id": category.id, "name": category.name },
        "created_at": profile.created_at,
        "submitted_at": profile.submitted_at,
        "verified_at": profile.verified_at,
        "created_by": created_by,
        "delivery_enabled": profile.delivery_enabled,
        "delivery_fee": profile.delivery_fee.to_i64(),
        "delivery_radius_km": profile.delivery_radius_km.as_ref().and_then(Decimal::to_f64),
        "show_contact": profile.show_contact,
        "zone": support::zone_json(profile.timezone),
        "timezone_source": profile.timezone_source,
        "has_ktp": profile.ktp_photo_path.is_some(),
        "stall_photo_url": format!("/admin/sellers/{}/stall-photo", profile.id),
        "owner": {
            "id": owner.id,
            "name": owner.name,
            "phone_display": support::phone_display(&owner.phone),
            "has_logged_in": owner.last_login_at.is_some(),
            "deactivated": owner.deactivated_at.is_some(),
        },
        "spot": spot.map(|spot| json!({
            "name": spot.name,
            "lat": spot.lat.to_f64(),
            "lng": spot.lng.to_f64(),
        })),
        "whatsapp": whatsapp,
    }))
}

pub async fn show(Params(id): Params<u64>, portal: Section<Portal>) -> laravel::Result<Page> {
    let profile = find_profile(id).await?;
    let seller = profile_props(&profile, &portal).await?;
    let history = history(profile.id).await?;
    let audit = audit_trail(profile.id, profile.user_id).await?;
    let deactivate_reasons = support::reason_items(sellers::reason_options("PEDAGANG_NONAKTIF").await?);
    let lapak = lapak_header(&profile).await?;
    let products_summary = products_card(profile.id).await?;
    let spots_summary = spots_card(profile.id).await?;
    let session = crate::services::selling_sessions::current(profile.id).await?;
    let recent_sessions = crate::services::selling_sessions::recent(profile.id, 10).await?;
    let stall_photo_public_url = crate::services::media::url(profile.stall_photo_public_path.as_deref()).await?;

    Ok(inertia::render(
        "Admin/Sellers/Show",
        props! {
            seller,
            history,
            audit,
            deactivate_reasons,
            lapak,
            products_summary,
            spots_summary,
            session,
            recent_sessions,
            stall_photo_public_url,
        },
    ))
}

/// W04 success page (no QR, no automatic sending; K-02).
pub async fn registered(Params(id): Params<u64>, portal: Section<Portal>) -> laravel::Result<Page> {
    let profile = find_profile(id).await?;
    let seller = profile_props(&profile, &portal).await?;

    Ok(inertia::render("Admin/Sellers/Registered", props! { seller }))
}

/// Head of W05/W13/W14/W15: stall name, verification chip, live chip, and the `<SellerTabs>`
/// counts (active products / active spots).
pub async fn lapak_header(profile: &SellerProfile) -> laravel::Result<serde_json::Value> {
    let id = i64::try_from(profile.id).unwrap_or_default();
    let products =
        db::query!("SELECT count(*) FROM tbm_products WHERE seller_profile_id = {id} AND deleted_at IS NULL")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
    let spots =
        db::query!("SELECT count(*) FROM tbm_seller_spots WHERE seller_profile_id = {id} AND deleted_at IS NULL")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
    let session = crate::services::selling_sessions::current(profile.id).await?;
    Ok(json!({
        "id": profile.id,
        "business_name": profile.business_name,
        "status": profile.verification_status,
        "status_label": rules::VerificationStatus::label(sellers::to_rules(profile.verification_status)),
        "zone": support::zone_json(profile.timezone),
        "selling": session.map(|session| json!({
            "status": session.selling_status,
            "status_label": session.selling_status_label,
            "mode": session.selling_mode,
            "mode_label": session.selling_mode_label,
            "spot_name": session.spot.and_then(|spot| spot.name),
        })),
        "tabs": { "products": products, "spots": spots },
    }))
}

/// W05 "Dagangan" card: "12 dagangan" + "9 tersedia · 2 habis · 1 disembunyikan Admin".
async fn products_card(profile_id: u64) -> laravel::Result<serde_json::Value> {
    let summary = crate::services::catalog::summary(profile_id).await?;
    Ok(json!({
        "total": summary.available + summary.unavailable + summary.hidden_by_admin,
        "available": summary.available,
        "unavailable": summary.unavailable,
        "hidden_by_admin": summary.hidden_by_admin,
        "without_photo": summary.without_photo,
        "label": summary.label,
    }))
}

/// W05 "Tempat & jadwal" card: count, primary spot with its schedule, spots without schedule.
async fn spots_card(profile_id: u64) -> laravel::Result<serde_json::Value> {
    let spots = crate::services::spots::list(profile_id).await?;
    let primary = spots.iter().find(|spot| spot.is_primary);
    Ok(json!({
        "total": spots.len(),
        "primary": primary.map(|spot| json!({
            "id": spot.id,
            "name": spot.name,
            "schedule_label": spot.schedule_label,
        })),
        "without_schedule": spots.iter().filter(|spot| !spot.has_schedule).count(),
    }))
}

fn selling_filter(selling: Option<&str>) -> db::Raw {
    match selling {
        Some("aktif") => db::raw!("s.selling_status IN ('BERJUALAN', 'ISTIRAHAT')"),
        Some("tidak") => db::raw!("s.selling_status = 'OFFLINE'"),
        _ => db::raw!("TRUE"),
    }
}

fn products_filter(products: Option<&str>) -> db::Raw {
    match products {
        Some("kosong") => db::raw!(
            "s.verification_status = 'TERVERIFIKASI' AND NOT EXISTS (
                 SELECT 1 FROM tbm_products pr WHERE pr.seller_profile_id = s.id AND pr.deleted_at IS NULL)"
        ),
        _ => db::raw!("TRUE"),
    }
}
