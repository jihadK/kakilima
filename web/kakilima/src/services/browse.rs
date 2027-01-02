//! E30 / E31 buyer browsing (PLAN-03 §5.3, Tahap A).
//!
//! Tahap A reads PLAN-01 data only: verified sellers with a saved spot inside the radius appear as
//! `USUAL` ("Biasanya di sini"). [`live_rows`] is where Tahap B adds the PLAN-02 session data;
//! until then it returns nothing, so the server never invents live positions.
//!
//! The buyer's position arrives already rounded ([`browse::rounded_center`], AT3-17) and is never
//! stored or logged; the cache key is a hash so even debug cache logs carry no coordinates.

use std::collections::HashSet;
use std::time::Duration;

use laravel::cache;
use laravel::db;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::domain::browse::{self, Completion, DeliveryOffer, NO_SCHEDULE_LABEL, Presence, SellingMode};
use crate::domain::geo::{self, BoundingBox, Coordinate};
use crate::domain::params::ParamSet;
use crate::domain::schedule;
use crate::domain::seller::{SellerType, SellingStatus, VerificationStatus};
use crate::domain::timezone::SellerTimezone;
use crate::services::{categories, media, settings};

const RADIUS_DEFAULT_CODE: &str = "cari.radius_default_km";
const DELIVERY_RADIUS_DEFAULT_CODE: &str = "pesanan.radius_antar_default_km";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LatLng {
    pub lat: f64,
    pub lng: f64,
}

impl From<Coordinate> for LatLng {
    fn from(point: Coordinate) -> Self {
        Self {
            lat: point.lat(),
            lng: point.lng(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BrowseCategory {
    pub id: i64,
    pub name: String,
    pub icon_url: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompletionJson {
    pub is_new: bool,
    pub percent: Option<u8>,
    pub orders: Option<u32>,
    pub label: String,
}

impl From<Completion> for CompletionJson {
    fn from(completion: Completion) -> Self {
        Self {
            is_new: completion.is_new,
            percent: completion.percent,
            orders: completion.orders,
            label: completion.label,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpotRef {
    pub id: i64,
    pub name: String,
    pub landmark: Option<String>,
    pub area_label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScheduleToday {
    pub label: String,
    pub is_now: bool,
}

/// One E30 item (`SellerNearby`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NearbySeller {
    pub id: i64,
    pub business_name: String,
    pub category: BrowseCategory,
    pub seller_type: String,
    pub seller_type_label: String,
    pub stall_photo_url: Option<String>,
    pub presence: String,
    pub selling_status: String,
    pub selling_status_label: String,
    pub selling_mode: Option<String>,
    pub selling_mode_label: Option<String>,
    pub position: LatLng,
    pub spot: Option<SpotRef>,
    pub distance_m: u32,
    pub distance_label: String,
    pub delivery_available: bool,
    pub delivery_fee: Option<i64>,
    pub completion: CompletionJson,
    pub matched_products: Vec<String>,
    pub schedule_today: Option<ScheduleToday>,
    pub timezone: String,
    pub timezone_label: String,
}

/// What E30 caches: the rows and whether more were cut off.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NearbyPage {
    pub rows: Vec<NearbySeller>,
    pub has_more: bool,
}

/// A checked E30 request. `center` is already rounded.
#[derive(Debug, Clone, PartialEq)]
pub struct NearbySearch {
    pub center: Coordinate,
    pub radius_km: f64,
    pub keyword: Option<String>,
    pub category_id: Option<i64>,
    pub mode: Option<SellingMode>,
    pub delivery: bool,
}

impl NearbySearch {
    /// DB3-2 key `cari:v1:…`, hashed so the rounded centre does not appear in cache logs.
    fn cache_key(&self, limit: u32) -> String {
        let plain = format!(
            "{:.3}|{:.3}|{:.3}|{}|{}|{}|{}|{limit}",
            self.center.lat(),
            self.center.lng(),
            self.radius_km,
            self.keyword.as_deref().unwrap_or_default(),
            self.category_id.unwrap_or_default(),
            self.mode.map(SellingMode::code).unwrap_or_default(),
            self.delivery,
        );
        format!("cari:v1:{}", hex::encode(Sha256::digest(plain.as_bytes())))
    }
}

/// Radius values in force: `cari.radius_default_km` and twice that as the server's maximum.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RadiusRules {
    pub default_km: f64,
    pub max_km: f64,
}

/// Parameters E30/E31 read on each request (AT-10, second sentence: display behaviour).
#[derive(Debug, Clone)]
pub struct BrowseParams {
    pub radius: RadiusRules,
    pub delivery_radius_default_km: f64,
}

pub async fn params() -> laravel::Result<BrowseParams> {
    let all = settings::all().await?;
    Ok(params_from(&settings::current_set(&all)))
}

fn params_from(set: &ParamSet) -> BrowseParams {
    let tenths = |code: &str, fallback: i64| set.number(code).unwrap_or(fallback) as f64 / 10.0;
    let default_km = tenths(RADIUS_DEFAULT_CODE, 30);
    BrowseParams {
        radius: RadiusRules {
            default_km,
            max_km: default_km * 2.0,
        },
        delivery_radius_default_km: tenths(DELIVERY_RADIUS_DEFAULT_CODE, 20),
    }
}

/// U3-12: the category exists (inactive is fine, AT-09); a deleted one does not.
pub async fn category_exists(id: i64) -> laravel::Result<bool> {
    let found = db::query!("SELECT 1 FROM tbm_categories WHERE id = {id} AND deleted_at IS NULL")
        .scalar::<i32>()
        .await?;
    Ok(found.is_some())
}

/// E30, cached for `ttl_seconds` (0 = no cache).
pub async fn nearby(search: &NearbySearch, limit: u32, ttl_seconds: u32) -> laravel::Result<NearbyPage> {
    if ttl_seconds == 0 {
        return find_nearby(search, limit).await;
    }
    let key = search.cache_key(limit);
    let ttl = Duration::from_secs(u64::from(ttl_seconds));
    cache::remember(&key, ttl, async || find_nearby(search, limit).await).await
}

async fn find_nearby(search: &NearbySearch, limit: u32) -> laravel::Result<NearbyPage> {
    let live = live_rows(search, limit).await?;
    let live_ids: HashSet<i64> = live.iter().map(|row| row.id).collect();
    let usual = if search.delivery {
        // AT3-10: a `USUAL` seller can never deliver.
        Vec::new()
    } else {
        usual_rows(search, limit).await?
    };

    let mut rows: Vec<NearbySeller> = live
        .into_iter()
        .chain(usual.into_iter().filter(|row| !live_ids.contains(&row.id)))
        .collect();
    rows.sort_by(|a, b| browse::result_order(order_key(a), order_key(b)));
    let has_more = rows.len() > limit as usize;
    rows.truncate(limit as usize);

    Ok(NearbyPage { rows, has_more })
}

fn order_key(row: &NearbySeller) -> (Presence, f64, &str) {
    let presence = if row.presence == Presence::Live.code() {
        Presence::Live
    } else {
        Presence::Usual
    };
    (presence, f64::from(row.distance_m), row.business_name.as_str())
}

/// `LIVE` rows (AT3-02). Tahap B: load the PLAN-02 sessions inside the box, keep those
/// [`browse::is_live`] accepts, apply the filters, and exclude them from [`usual_rows`] in SQL.
async fn live_rows(_search: &NearbySearch, _limit: u32) -> laravel::Result<Vec<NearbySeller>> {
    Ok(Vec::new())
}

#[derive(Debug, db::FromRow)]
struct UsualRow {
    seller_id: i64,
    spot_id: i64,
    spot_name: String,
    landmark: Option<String>,
    custom_area_name: Option<String>,
    address: Option<String>,
    area_name: Option<String>,
    lat: f64,
    lng: f64,
    distance_m: f64,
    business_name: String,
    seller_type: String,
    timezone: String,
    category_id: i64,
    category_name: String,
    icon_path: Option<String>,
    stall_photo_thumb_path: Option<String>,
}

/// §5.3 step 3: saved spots inside the bounding box (index `(lat, lng)`), the nearest one per
/// seller, then haversine, AT3-01, the filters and AT3-07. One row over the limit for `has_more`.
async fn usual_rows(search: &NearbySearch, limit: u32) -> laravel::Result<Vec<NearbySeller>> {
    let radius_m = search.radius_km * 1000.0;
    let bbox = BoundingBox::around(search.center, radius_m);
    let (min_lat, max_lat, min_lng, max_lng) = (bbox.min_lat, bbox.max_lat, bbox.min_lng, bbox.max_lng);
    let (clat, clng) = (search.center.lat(), search.center.lng());
    let earth = geo::EARTH_RADIUS_M;
    let types = browse::usual_types_for(search.mode);
    let category_id = search.category_id;
    let pattern = search.keyword.as_deref().map(browse::contains_pattern);
    let fetch = i64::from(limit) + 1;

    let rows = db::query!(
        "SELECT n.seller_id, n.spot_id, n.spot_name, n.landmark, n.custom_area_name, n.address,
                a.name AS area_name, n.lat, n.lng, n.distance_m,
                p.business_name, p.seller_type, p.timezone,
                k.id AS category_id, k.name AS category_name, k.icon_path, p.stall_photo_thumb_path
         FROM (
             SELECT DISTINCT ON (s.seller_profile_id)
                    s.seller_profile_id AS seller_id, s.id AS spot_id, s.name AS spot_name,
                    s.landmark, s.custom_area_name, s.address, s.area_code,
                    s.lat::float8 AS lat, s.lng::float8 AS lng,
                    2 * {earth}::float8 * asin(least(1, sqrt(
                        power(sin(radians(s.lat::float8 - {clat}::float8) / 2), 2)
                        + cos(radians({clat}::float8)) * cos(radians(s.lat::float8))
                          * power(sin(radians(s.lng::float8 - {clng}::float8) / 2), 2)
                    ))) AS distance_m
             FROM tbm_seller_spots s
             WHERE s.deleted_at IS NULL
               AND s.lat BETWEEN {min_lat}::numeric AND {max_lat}::numeric
               AND s.lng BETWEEN {min_lng}::numeric AND {max_lng}::numeric
             ORDER BY s.seller_profile_id, distance_m, s.is_primary DESC, s.id
         ) n
         JOIN tbm_seller_profiles p ON p.id = n.seller_id
         JOIN tbm_users u ON u.id = p.user_id
         JOIN tbm_categories k ON k.id = p.category_id
         LEFT JOIN tbm_areas a ON a.code = n.area_code
         WHERE n.distance_m <= {radius_m}::float8
           AND p.verification_status = 'TERVERIFIKASI'
           AND p.deleted_at IS NULL
           AND u.deactivated_at IS NULL
           AND u.deleted_at IS NULL
           AND p.seller_type IN ({...types})
           AND ({category_id}::bigint IS NULL OR p.category_id = {category_id}::bigint)
           AND ({pattern}::text IS NULL
                OR p.business_name ILIKE {pattern}::text
                OR k.name ILIKE {pattern}::text)
         ORDER BY n.distance_m, lower(p.business_name), p.id
         LIMIT {fetch}"
    )
    .select_as::<UsualRow>()
    .await?;

    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        items.push(usual_item(row).await?);
    }
    Ok(items)
}

async fn usual_item(row: UsualRow) -> laravel::Result<NearbySeller> {
    let seller_type = SellerType::parse(&row.seller_type).unwrap_or(SellerType::Keliling);
    let zone = SellerTimezone::parse(&row.timezone).unwrap_or_default();
    let status = browse::shown_status(SellingStatus::Offline, Some(Presence::Usual));
    let area_label = browse::area_label(
        row.custom_area_name.as_deref(),
        row.area_name.as_deref(),
        row.address.as_deref(),
    );

    Ok(NearbySeller {
        id: row.seller_id,
        business_name: row.business_name,
        category: BrowseCategory {
            id: row.category_id,
            name: row.category_name,
            icon_url: categories::icon_url(row.icon_path.as_deref()).await?,
        },
        seller_type: seller_type.code().to_owned(),
        seller_type_label: seller_type.label().to_owned(),
        stall_photo_url: media::url(row.stall_photo_thumb_path.as_deref()).await?,
        presence: Presence::Usual.code().to_owned(),
        selling_status: status.code().to_owned(),
        selling_status_label: status.label().to_owned(),
        selling_mode: None,
        selling_mode_label: None,
        position: LatLng {
            lat: row.lat,
            lng: row.lng,
        },
        spot: Some(SpotRef {
            id: row.spot_id,
            name: row.spot_name,
            landmark: row.landmark,
            area_label,
        }),
        distance_m: meters(row.distance_m),
        distance_label: browse::distance_label(row.distance_m),
        delivery_available: false,
        delivery_fee: None,
        completion: Completion::new_seller().into(),
        matched_products: Vec::new(),
        schedule_today: None,
        timezone: zone.iana().to_owned(),
        timezone_label: zone.label().to_owned(),
    })
}

fn meters(distance_m: f64) -> u32 {
    distance_m.max(0.0).round() as u32
}

// ---------------------------------------------------------------------------------------------
// E31

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SellerDelivery {
    pub enabled: bool,
    pub available_now: bool,
    pub fee: Option<i64>,
    pub radius_km: Option<f64>,
    pub available_here: Option<bool>,
    pub label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SpotSchedule {
    pub days: Vec<u8>,
    pub days_label: String,
    pub start: String,
    pub end: String,
    pub hours_label: String,
    pub crosses_midnight: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SellerSpot {
    pub id: i64,
    pub name: String,
    pub address: Option<String>,
    pub landmark: Option<String>,
    pub area_label: Option<String>,
    pub photo_url: Option<String>,
    pub lat: f64,
    pub lng: f64,
    /// Since 0.5.1: metres from the rounded `lat`/`lng` query, `None` without it.
    pub distance_m: Option<u32>,
    pub is_current: bool,
    pub schedules: Vec<SpotSchedule>,
    pub schedule_label: String,
    pub is_today: bool,
}

/// E31 `SellerDetail`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SellerDetail {
    pub id: i64,
    pub business_name: String,
    pub category: BrowseCategory,
    pub seller_type: &'static str,
    pub seller_type_label: &'static str,
    pub stall_photo_url: Option<String>,
    pub presence: Option<&'static str>,
    pub selling_status: &'static str,
    pub selling_status_label: &'static str,
    pub selling_mode: Option<&'static str>,
    pub selling_mode_label: Option<&'static str>,
    pub status_text: String,
    pub position: Option<LatLng>,
    pub distance_m: Option<u32>,
    pub distance_label: Option<String>,
    pub delivery: SellerDelivery,
    pub completion: CompletionJson,
    pub contact_available: bool,
    pub spots: Vec<SellerSpot>,
    pub timezone: &'static str,
    pub timezone_label: &'static str,
}

#[derive(Debug, db::FromRow)]
struct ProfileRow {
    id: i64,
    business_name: String,
    seller_type: String,
    verification_status: String,
    selling_status: String,
    delivery_enabled: bool,
    delivery_fee: i64,
    delivery_radius_km: Option<f64>,
    delivery_available_now: bool,
    show_contact: bool,
    timezone: String,
    profile_deleted: bool,
    account_inactive: bool,
    category_id: i64,
    category_name: String,
    icon_path: Option<String>,
    stall_photo_public_path: Option<String>,
}

#[derive(Debug, db::FromRow)]
struct SpotRow {
    id: i64,
    name: String,
    address: Option<String>,
    landmark: Option<String>,
    custom_area_name: Option<String>,
    area_name: Option<String>,
    lat: f64,
    lng: f64,
    photo_public_path: Option<String>,
}

/// E31. `None` = 404 (missing or not listed, AT3-01 — the two are not told apart).
/// `center` is the rounded buyer position, if sent.
pub async fn detail(
    id: i64,
    center: Option<Coordinate>,
    params: &BrowseParams,
) -> laravel::Result<Option<SellerDetail>> {
    let Some(profile) = db::query!(
        "SELECT p.id, p.business_name, p.seller_type, p.verification_status, p.selling_status,
                p.delivery_enabled, p.delivery_fee::int8 AS delivery_fee,
                p.delivery_radius_km::float8 AS delivery_radius_km, p.delivery_available_now,
                p.show_contact, p.timezone,
                p.deleted_at IS NOT NULL AS profile_deleted,
                (u.deactivated_at IS NOT NULL OR u.deleted_at IS NOT NULL) AS account_inactive,
                k.id AS category_id, k.name AS category_name, k.icon_path, p.stall_photo_public_path
         FROM tbm_seller_profiles p
         JOIN tbm_users u ON u.id = p.user_id
         JOIN tbm_categories k ON k.id = p.category_id
         WHERE p.id = {id}"
    )
    .select_one_as::<ProfileRow>()
    .await?
    else {
        return Ok(None);
    };

    let verification = VerificationStatus::parse(&profile.verification_status);
    let listed =
        verification.is_some_and(|status| browse::is_listed(status, profile.profile_deleted, profile.account_inactive));
    if !listed {
        return Ok(None);
    }

    let spots = db::query!(
        "SELECT s.id, s.name, s.address, s.landmark, s.custom_area_name, a.name AS area_name,
                s.lat::float8 AS lat, s.lng::float8 AS lng, s.photo_public_path
         FROM tbm_seller_spots s
         LEFT JOIN tbm_areas a ON a.code = s.area_code
         WHERE s.seller_profile_id = {id} AND s.deleted_at IS NULL
         ORDER BY s.is_primary DESC, s.last_used_at DESC NULLS LAST, s.id"
    )
    .select_as::<SpotRow>()
    .await?;

    let stored_status = SellingStatus::parse(&profile.selling_status).unwrap_or_default();
    // Tahap B: the session snapshot decides `LIVE` through `browse::is_live`.
    let presence = (!spots.is_empty()).then_some(Presence::Usual);
    let status = browse::shown_status(stored_status, presence);

    let nearest = center.and_then(|center| {
        spots
            .iter()
            .filter_map(|spot| Coordinate::new(spot.lat, spot.lng).ok())
            .map(|point| geo::distance_m(center, point))
            .min_by(f64::total_cmp)
    });

    let offer = DeliveryOffer {
        enabled: profile.delivery_enabled,
        available_now: profile.delivery_available_now,
        radius_km: profile.delivery_radius_km.unwrap_or(params.delivery_radius_default_km),
    };
    let delivery = SellerDelivery {
        enabled: offer.enabled,
        available_now: browse::delivers_now(presence, status, offer),
        fee: offer.enabled.then_some(profile.delivery_fee),
        radius_km: offer.enabled.then_some(offer.radius_km),
        available_here: center.and_then(|_| browse::can_deliver(presence, status, offer, nearest)),
        label: browse::delivery_label(presence, status, offer, profile.delivery_fee),
    };

    let seller_type = SellerType::parse(&profile.seller_type).unwrap_or(SellerType::Keliling);
    let zone = SellerTimezone::parse(&profile.timezone).unwrap_or_default();

    Ok(Some(SellerDetail {
        id: profile.id,
        business_name: profile.business_name,
        category: BrowseCategory {
            id: profile.category_id,
            name: profile.category_name,
            icon_url: categories::icon_url(profile.icon_path.as_deref()).await?,
        },
        seller_type: seller_type.code(),
        seller_type_label: seller_type.label(),
        stall_photo_url: media::url(profile.stall_photo_public_path.as_deref()).await?,
        presence: presence.map(Presence::code),
        selling_status: status.code(),
        selling_status_label: status.label(),
        selling_mode: None,
        selling_mode_label: None,
        status_text: browse::status_text(status, None, None),
        position: None,
        distance_m: nearest.map(meters),
        distance_label: nearest.map(browse::distance_label),
        delivery,
        completion: Completion::new_seller().into(),
        contact_available: profile.show_contact,
        spots: detail_spots(profile.id, spots, center, zone).await?,
        timezone: zone.iana(),
        timezone_label: zone.label(),
    }))
}

/// AT3-05 order: a schedule today first, then the query order (primary, last used); at most five.
async fn detail_spots(
    profile_id: i64,
    spots: Vec<SpotRow>,
    center: Option<Coordinate>,
    zone: SellerTimezone,
) -> laravel::Result<Vec<SellerSpot>> {
    let schedules = crate::services::spots::entries_by_spot(u64::try_from(profile_id).unwrap_or_default()).await?;
    let now = laravel::now().timestamp();
    let mut items = Vec::new();
    for spot in spots {
        let photo_url = media::url(spot.photo_public_path.as_deref()).await?;
        let distance = center.and_then(|center| {
            Coordinate::new(spot.lat, spot.lng)
                .ok()
                .map(|point| meters(geo::distance_m(center, point)))
        });
        let entries = schedules.get(&spot.id).map(Vec::as_slice).unwrap_or_default();
        let mut item = detail_spot(spot, photo_url, distance);
        item.schedules = schedule::group(entries)
            .into_iter()
            .map(|group| SpotSchedule {
                days_label: group.days_label(),
                start: group.start.to_string(),
                end: group.end.to_string(),
                hours_label: schedule::hours_label(group.start, group.end),
                crosses_midnight: group.crosses_midnight(),
                days: group.days,
            })
            .collect();
        item.schedule_label = schedule::summary_label(entries);
        item.is_today = schedule::today(entries, now, zone).is_some();
        items.push(item);
    }
    items.sort_by_key(|item| !item.is_today);
    items.truncate(browse::DETAIL_SPOTS_MAX);
    Ok(items)
}

fn detail_spot(spot: SpotRow, photo_url: Option<String>, distance_m: Option<u32>) -> SellerSpot {
    let area_label = browse::area_label(
        spot.custom_area_name.as_deref(),
        spot.area_name.as_deref(),
        spot.address.as_deref(),
    );
    SellerSpot {
        id: spot.id,
        name: spot.name,
        address: spot.address,
        landmark: spot.landmark,
        area_label,
        photo_url,
        lat: spot.lat,
        lng: spot.lng,
        distance_m,
        is_current: false,
        schedules: Vec::new(),
        schedule_label: NO_SCHEDULE_LABEL.to_owned(),
        is_today: false,
    }
}

#[derive(Debug, db::FromRow)]
struct ContactRow {
    business_name: String,
    verification_status: String,
    show_contact: bool,
    profile_deleted: bool,
    account_inactive: bool,
    phone: String,
}

/// E33: the seller's number, when the stall is listed (AT3-01) and shows it (AT3-15).
pub enum Contact {
    NotListed,
    Hidden,
    Shown { business_name: String, phone: String },
}

pub async fn contact(id: i64) -> laravel::Result<Contact> {
    let Some(row) = db::query!(
        "SELECT p.business_name, p.verification_status, p.show_contact,
                p.deleted_at IS NOT NULL AS profile_deleted,
                (u.deactivated_at IS NOT NULL OR u.deleted_at IS NOT NULL) AS account_inactive,
                u.phone
         FROM tbm_seller_profiles p
         JOIN tbm_users u ON u.id = p.user_id
         WHERE p.id = {id}"
    )
    .select_one_as::<ContactRow>()
    .await?
    else {
        return Ok(Contact::NotListed);
    };
    let listed = VerificationStatus::parse(&row.verification_status)
        .is_some_and(|status| browse::is_listed(status, row.profile_deleted, row.account_inactive));

    Ok(match (listed, row.show_contact) {
        (false, _) => Contact::NotListed,
        (true, false) => Contact::Hidden,
        (true, true) => Contact::Shown {
            business_name: row.business_name,
            phone: row.phone,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn search(lat: f64, lng: f64) -> NearbySearch {
        NearbySearch {
            center: browse::rounded_center(lat, lng),
            radius_km: 3.0,
            keyword: Some("bakso".into()),
            category_id: None,
            mode: None,
            delivery: false,
        }
    }

    #[test]
    fn the_cache_key_hides_the_center_and_follows_the_rounding() {
        let key = search(-6.889_912, 107.593_876).cache_key(50);
        assert!(key.starts_with("cari:v1:"));
        assert!(!key.contains("6.89") && !key.contains("107"), "{key}");
        assert_eq!(key, search(-6.890_2, 107.594_3).cache_key(50), "same 3-decimal cell");
        assert_ne!(key, search(-6.891, 107.594).cache_key(50));
        assert_ne!(key, search(-6.889_912, 107.593_876).cache_key(10));
    }

    #[test]
    fn params_read_tenths_and_double_the_default_radius() {
        let params = params_from(&ParamSet::defaults());
        assert_eq!(
            params.radius,
            RadiusRules {
                default_km: 3.0,
                max_km: 6.0
            }
        );
        assert_eq!(params.delivery_radius_default_km, 2.0);
    }
}
