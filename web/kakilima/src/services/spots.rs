//! Tempat mangkal & jadwal (PLAN-02 AT2-10..AT2-16, AT2-24, AT2-26, KPT-139, KPT-142, KPT-164).
//!
//! W14 (Admin) now; E46–E50 later. An Admin picks the point on purpose, so a spot close to another
//! is only a warning and a full stall is refused instead of removing a spot automatically
//! (`domain::spots::Creator::Admin`, SPEC-PLAN-02-admin #2). Saving a spot replaces its whole
//! schedule in the same transaction and bumps the spot's `updated_at` (the version the panel sends
//! back).

use std::collections::HashMap;

use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Time;
use serde::Serialize;
use serde_json::json;

use crate::config::lapak::Lapak;
use crate::domain::browse;
use crate::domain::geo::{self, BoundingBox, Coordinate};
use crate::domain::media::Folder;
use crate::domain::params::TimeOfDay;
use crate::domain::schedule::{self, Entry, OtherSpot, RowInput, ScheduleError};
use crate::domain::spots::{self, Creator, NewSpotPlan, Spot, SpotError};
use crate::domain::version;
use crate::models::{SellerProfile, SellerSpot, SpotSchedule, SpotSource};
use crate::services::lapak::{self, AdminMark, Area, Change, Outcome, Rejection};
use crate::services::media::{self, Upload};
use crate::services::settings;

pub const LIMIT_MESSAGE: &str = "Tempat sudah 10. Hapus tempat yang tidak dipakai lagi.";
pub const IN_USE_MESSAGE: &str = "Tempat ini sedang dipakai pedagang untuk mangkal.";
pub const POINT_MISSING: &str = "Pilih titik di peta.";
pub const POINT_OUTSIDE: &str = "Titik harus di wilayah Indonesia.";
pub const NAME_MESSAGE: &str = "Nama tempat 2–60 huruf.";
const CUSTOM_AREA_MAX: usize = 100;

#[derive(Debug, Clone, Serialize)]
pub struct ScheduleGroup {
    pub days: Vec<u8>,
    pub days_label: String,
    /// `HH:MM`
    pub start: String,
    pub end: String,
    /// "16.00–21.00"
    pub hours_label: String,
    /// KPT-142: the row ends on the next day.
    pub crosses_midnight: bool,
}

/// One W14 card (and later E46 item).
#[derive(Debug, Clone, Serialize)]
pub struct SpotView {
    pub id: u64,
    pub name: String,
    pub address: Option<String>,
    pub landmark: Option<String>,
    pub area_code: Option<String>,
    pub area_label: Option<String>,
    pub custom_area_name: Option<String>,
    pub lat: f64,
    pub lng: f64,
    /// 640 px public copy.
    pub photo_url: Option<String>,
    /// 160 px public copy.
    pub photo_thumb_url: Option<String>,
    pub is_primary: bool,
    /// The running Mangkal session stands here (AT2-16: cannot be deleted).
    pub is_current: bool,
    /// `ADMIN` (W04/W14) or `PEDAGANG` (from the phone's GPS).
    pub source: SpotSource,
    pub last_used_at: Option<Timestamp>,
    /// BUG-017: when the running session started using this spot (`null` unless `is_current`).
    pub in_use_since: Option<Timestamp>,
    pub schedules: Vec<ScheduleGroup>,
    pub schedule_label: String,
    pub has_schedule: bool,
    pub updated_by_admin: Option<AdminMark>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, db::FromRow)]
struct SpotRow {
    id: i64,
    name: String,
    address: Option<String>,
    landmark: Option<String>,
    area_code: Option<String>,
    area_name: Option<String>,
    custom_area_name: Option<String>,
    lat: f64,
    lng: f64,
    photo_public_path: Option<String>,
    photo_thumb_path: Option<String>,
    is_primary: bool,
    source: String,
    last_used_at: Option<Timestamp>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Debug, db::FromRow)]
struct ScheduleRow {
    seller_spot_id: i64,
    day_of_week: i16,
    start_time: Time,
    end_time: Time,
}

fn time_of_day(time: Time) -> TimeOfDay {
    TimeOfDay::hm(time.hour() as u16, time.minute() as u16)
}

fn civil(time: TimeOfDay) -> Time {
    let minutes = time.minutes();
    Time::constant((minutes / 60) as i8, (minutes % 60) as i8, 0, 0)
}

/// Every active spot's schedule entries, by spot id.
pub async fn entries_by_spot(profile_id: u64) -> laravel::Result<HashMap<i64, Vec<Entry>>> {
    let id = i64::try_from(profile_id).unwrap_or_default();
    let rows = db::query!(
        "SELECT k.seller_spot_id, k.day_of_week, k.start_time, k.end_time
         FROM tbm_seller_spot_schedules k
         JOIN tbm_seller_spots s ON s.id = k.seller_spot_id
         WHERE s.seller_profile_id = {id} AND s.deleted_at IS NULL
         ORDER BY k.seller_spot_id, k.day_of_week, k.start_time"
    )
    .select_as::<ScheduleRow>()
    .await?;
    let mut map: HashMap<i64, Vec<Entry>> = HashMap::new();
    for row in rows {
        let day = u8::try_from(row.day_of_week).unwrap_or(1);
        if let Ok(entry) = Entry::new(day, time_of_day(row.start_time), time_of_day(row.end_time)) {
            map.entry(row.seller_spot_id).or_default().push(entry);
        }
    }
    Ok(map)
}

/// The spot the running Mangkal session stands on and when the session started.
async fn current_use(profile_id: u64) -> laravel::Result<Option<(i64, Timestamp)>> {
    #[derive(db::FromRow)]
    struct Row {
        current_spot_id: i64,
        started_at: Timestamp,
    }
    let id = i64::try_from(profile_id).unwrap_or_default();
    Ok(db::query!(
        "SELECT l.current_spot_id, s.started_at
         FROM tbr_seller_live_positions l
         JOIN tbr_selling_sessions s ON s.id = l.session_id
         WHERE l.seller_profile_id = {id} AND l.current_spot_id IS NOT NULL"
    )
    .select_one_as::<Row>()
    .await?
    .map(|row| (row.current_spot_id, row.started_at)))
}

/// The spot of the running Mangkal session, if any.
pub async fn current_spot_id(profile_id: u64) -> laravel::Result<Option<i64>> {
    let id = i64::try_from(profile_id).unwrap_or_default();
    Ok(
        db::query!("SELECT current_spot_id FROM tbr_seller_live_positions WHERE seller_profile_id = {id}")
            .scalar::<Option<i64>>()
            .await?
            .flatten(),
    )
}

pub fn groups(entries: &[Entry]) -> Vec<ScheduleGroup> {
    schedule::group(entries)
        .into_iter()
        .map(|group| ScheduleGroup {
            days_label: group.days_label(),
            start: group.start.to_string(),
            end: group.end.to_string(),
            hours_label: schedule::hours_label(group.start, group.end),
            crosses_midnight: group.crosses_midnight(),
            days: group.days,
        })
        .collect()
}

async fn rows(profile_id: u64) -> laravel::Result<Vec<SpotRow>> {
    let id = i64::try_from(profile_id).unwrap_or_default();
    db::query!(
        "SELECT s.id, s.name, s.address, s.landmark, s.area_code, a.name AS area_name, s.custom_area_name,
                s.lat::float8 AS lat, s.lng::float8 AS lng, s.photo_public_path, s.photo_thumb_path,
                s.is_primary, s.source, s.last_used_at, s.created_at, s.updated_at
         FROM tbm_seller_spots s
         LEFT JOIN tbm_areas a ON a.code = s.area_code
         WHERE s.seller_profile_id = {id} AND s.deleted_at IS NULL
         ORDER BY s.is_primary DESC, s.last_used_at DESC NULLS LAST, s.id"
    )
    .select_as::<SpotRow>()
    .await
}

/// W14 list: primary first, then most recently used (same order as H25 and E31).
pub async fn list(profile_id: u64) -> laravel::Result<Vec<SpotView>> {
    let rows = rows(profile_id).await?;
    let mut entries = entries_by_spot(profile_id).await?;
    let current = current_use(profile_id).await?;
    let marks = lapak::admin_marks(profile_id, "spot_id", &["spot.", "schedule."]).await?;
    let mut views = Vec::with_capacity(rows.len());
    for row in rows {
        let spot_entries = entries.remove(&row.id).unwrap_or_default();
        let is_current = current.is_some_and(|(spot, _)| spot == row.id);
        // BUG-017: a missing or older `last_used_at` on the spot in use (seeded sessions, a
        // session that moved here) falls back to the session start.
        let in_use_since = current
            .filter(|_| is_current)
            .map(|(_, started)| row.last_used_at.filter(|at| *at >= started).unwrap_or(started));
        let last_used_at = in_use_since.max(row.last_used_at);
        views.push(SpotView {
            id: row.id as u64,
            area_label: browse::area_label(
                row.custom_area_name.as_deref(),
                row.area_name.as_deref(),
                row.address.as_deref(),
            ),
            photo_url: media::url(row.photo_public_path.as_deref()).await?,
            photo_thumb_url: media::url(row.photo_thumb_path.as_deref()).await?,
            is_current,
            in_use_since,
            source: if row.source == "PEDAGANG" {
                SpotSource::Pedagang
            } else {
                SpotSource::Admin
            },
            schedules: groups(&spot_entries),
            schedule_label: schedule::summary_label(&spot_entries),
            has_schedule: !spot_entries.is_empty(),
            updated_by_admin: marks.get(&row.id).cloned(),
            name: row.name,
            address: row.address,
            landmark: row.landmark,
            area_code: row.area_code,
            custom_area_name: row.custom_area_name,
            lat: row.lat,
            lng: row.lng,
            is_primary: row.is_primary,
            last_used_at,
            created_at: row.created_at,
            updated_at: row.updated_at,
        });
    }
    Ok(views)
}

fn rule_spots(views: &[SpotView]) -> Vec<Spot> {
    views
        .iter()
        .filter_map(|view| {
            Some(Spot {
                id: view.id as i64,
                position: Coordinate::new(view.lat, view.lng).ok()?,
                is_primary: view.is_primary,
                has_schedule: view.has_schedule,
                in_use: view.is_current,
                last_used_at: view.last_used_at,
                created_at: view.created_at,
            })
        })
        .collect()
}

/// BUG-014 / AT2-15: the spot that becomes primary if the primary one is deleted, by the same
/// rule as [`delete`] (`None` without a primary or without another spot).
pub fn primary_successor(views: &[SpotView]) -> Option<u64> {
    let primary = views.iter().find(|view| view.is_primary)?;
    let remaining: Vec<SpotView> = views.iter().filter(|view| view.id != primary.id).cloned().collect();
    spots::next_primary(&rule_spots(&remaining)).map(|id| id as u64)
}

/// KPT-139 banner: the spot the Admin is advised to delete when the stall is full.
pub fn removal_suggestion(views: &[SpotView]) -> Option<u64> {
    spots::replace_candidate(&rule_spots(views), Lapak::current().max_spots as usize).map(|id| id as u64)
}

/// `lokasi.mangkal_radius_m` (AT2-11 warning radius).
pub async fn mangkal_radius_m() -> laravel::Result<f64> {
    let all = settings::all().await?;
    Ok(settings::current_set(&all)
        .number("lokasi.mangkal_radius_m")
        .unwrap_or(150) as f64)
}

/// One schedule row as received: days + `HH:MM` / `HH.MM` times.
#[derive(Debug, Clone)]
pub struct ScheduleInput {
    pub days: Vec<u8>,
    pub start: String,
    pub end: String,
}

/// W14 panel fields.
#[derive(Debug, Clone, Default)]
pub struct SpotFields {
    pub name: Option<String>,
    pub address: Option<String>,
    pub landmark: Option<String>,
    pub lat: Option<f64>,
    pub lng: Option<f64>,
    pub area_code: Option<String>,
    pub custom_area_name: Option<String>,
    pub is_primary: bool,
    pub schedules: Vec<ScheduleInput>,
    pub photo: Option<Upload>,
    pub remove_photo: bool,
}

/// E50 `warnings[]` / W14 yellow line (AT2-13): saved anyway.
#[derive(Debug, Clone, Serialize)]
pub struct ScheduleWarning {
    pub day: u8,
    pub other_spot_id: i64,
    pub other_spot_name: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Saved {
    pub spot: SpotView,
    pub warnings: Vec<ScheduleWarning>,
    /// AT2-11: another saved spot lies within the Mangkal radius (Admin chose to keep both).
    pub near_spot_id: Option<i64>,
}

struct Checked {
    position: Coordinate,
    name: Option<String>,
    address: Option<String>,
    landmark: Option<String>,
    custom_area_name: Option<String>,
    entries: Vec<Entry>,
}

/// SPEC W14: `1600`, `16`, `16.00`, `16:00` and `6:30` all mean the same clock time.
fn normalize_time(text: &str) -> String {
    let text = text.trim().replace('.', ":");
    if !text.is_empty() && text.len() <= 4 && text.bytes().all(|b| b.is_ascii_digit()) {
        return match text.len() {
            1 | 2 => format!("{text:0>2}:00"),
            _ => {
                let (h, m) = text.split_at(text.len() - 2);
                format!("{h:0>2}:{m}")
            }
        };
    }
    match text.split_once(':') {
        Some((h, m)) if h.len() == 1 => format!("0{h}:{m}"),
        _ => text,
    }
}

fn schedule_field(error: ScheduleError, index: Option<usize>) -> (String, String) {
    let field = match (error, index) {
        (ScheduleError::NoDays | ScheduleError::DayOutOfRange, Some(i)) => format!("schedules.{i}.days"),
        (ScheduleError::TimeInvalid | ScheduleError::SameStartAndEnd, Some(i)) => format!("schedules.{i}.start"),
        _ => "schedules".to_owned(),
    };
    let message = match error {
        ScheduleError::TimeInvalid => "Jam tidak valid. Contoh: 16.00.".to_owned(),
        other => other.message(),
    };
    (field, message)
}

fn check_schedules(rows: &[ScheduleInput]) -> Result<Vec<Entry>, Vec<(String, String)>> {
    let normalized: Vec<(String, String)> = rows
        .iter()
        .map(|row| (normalize_time(&row.start), normalize_time(&row.end)))
        .collect();
    // Row-level errors first, so the message lands under the row that is wrong.
    let mut errors = Vec::new();
    for (index, (row, (start, end))) in rows.iter().zip(&normalized).enumerate() {
        let one = [RowInput {
            days: &row.days,
            start,
            end,
        }];
        if let Err(error) = schedule::parse_rows(&one)
            && !matches!(error, ScheduleError::Overlap(_))
        {
            errors.push(schedule_field(error, Some(index)));
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    let inputs: Vec<RowInput<'_>> = rows
        .iter()
        .zip(&normalized)
        .map(|(row, (start, end))| RowInput {
            days: &row.days,
            start,
            end,
        })
        .collect();
    schedule::parse_rows(&inputs).map_err(|error| vec![schedule_field(error, None)])
}

fn check(fields: &SpotFields) -> Result<Checked, Vec<(String, String)>> {
    let mut errors = Vec::new();
    let position = match (fields.lat, fields.lng) {
        (Some(lat), Some(lng))
            if (browse::LAT_RANGE.0..=browse::LAT_RANGE.1).contains(&lat)
                && (browse::LNG_RANGE.0..=browse::LNG_RANGE.1).contains(&lng) =>
        {
            Coordinate::new(lat, lng).ok()
        }
        (Some(_), Some(_)) => {
            errors.push(("lat".to_owned(), POINT_OUTSIDE.to_owned()));
            None
        }
        _ => {
            errors.push(("lat".to_owned(), POINT_MISSING.to_owned()));
            None
        }
    };
    let name = match fields.name.as_deref().map(str::trim).filter(|name| !name.is_empty()) {
        Some(given) => match spots::spot_name(Some(given), None, 0) {
            Ok(name) => Some(name),
            Err(_) => {
                errors.push(("name".to_owned(), NAME_MESSAGE.to_owned()));
                None
            }
        },
        None => None,
    };
    let landmark = spots::landmark(fields.landmark.as_deref()).unwrap_or_else(|error| {
        errors.push(("landmark".to_owned(), error.message()));
        None
    });
    let address = spots::address(fields.address.as_deref()).unwrap_or_else(|error| {
        errors.push(("address".to_owned(), error.message()));
        None
    });
    let custom_area_name = fields
        .custom_area_name
        .as_deref()
        .map(|text| text.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|text| !text.is_empty());
    if custom_area_name
        .as_deref()
        .is_some_and(|text| text.chars().count() < 2 || text.chars().count() > CUSTOM_AREA_MAX)
    {
        errors.push(("custom_area_name".to_owned(), "Nama daerah 2–100 huruf.".to_owned()));
    }
    let entries = check_schedules(&fields.schedules).unwrap_or_else(|more| {
        errors.extend(more);
        Vec::new()
    });
    match position {
        Some(position) if errors.is_empty() => Ok(Checked {
            position,
            name,
            address,
            landmark,
            custom_area_name,
            entries,
        }),
        _ => Err(errors),
    }
}

#[derive(Debug, db::FromRow)]
struct NearestArea {
    code: String,
    name: String,
    lat: f64,
    lng: f64,
}

/// AT2-14 / BUG-011: how far the automatic area may be from the point.
const VILLAGE_MAX_M: f64 = 5_000.0;
const DISTRICT_MAX_M: f64 = 10_000.0;
/// Another spot of the same stall this close shares its area.
pub const SAME_STALL_AREA_MAX_M: f64 = 1_000.0;

/// Nearest active area of `level` whose centroid lies within `max_m` of `position`.
async fn nearest_area(level: &str, position: Coordinate, max_m: f64) -> laravel::Result<Option<NearestArea>> {
    let (lat, lng) = (position.lat(), position.lng());
    let bounds = BoundingBox::around(position, max_m);
    let (min_lat, max_lat, min_lng, max_lng) = (bounds.min_lat, bounds.max_lat, bounds.min_lng, bounds.max_lng);
    let found = db::query!(
        "SELECT code, name, lat::float8 AS lat, lng::float8 AS lng FROM tbm_areas
         WHERE is_active AND level = {level} AND lat IS NOT NULL AND lng IS NOT NULL
           AND lat BETWEEN {min_lat}::numeric AND {max_lat}::numeric
           AND lng BETWEEN {min_lng}::numeric AND {max_lng}::numeric
         ORDER BY (lat - {lat}::numeric)^2 + ((lng - {lng}::numeric) * cos(radians({lat})))^2
         LIMIT 1"
    )
    .select_one_as::<NearestArea>()
    .await?;
    Ok(found.filter(|area| {
        Coordinate::new(area.lat, area.lng).is_ok_and(|centre| geo::within_radius(position, centre, max_m))
    }))
}

/// The area of the stall's own nearest spot within [`SAME_STALL_AREA_MAX_M`] that has one.
async fn same_stall_area(profile_id: u64, position: Coordinate) -> laravel::Result<Option<(String, String)>> {
    #[derive(Debug, db::FromRow)]
    struct Row {
        area_code: String,
        area_name: String,
        lat: f64,
        lng: f64,
    }
    let id = i64::try_from(profile_id).unwrap_or_default();
    let rows = db::query!(
        "SELECT s.area_code, a.name AS area_name, s.lat::float8 AS lat, s.lng::float8 AS lng
         FROM tbm_seller_spots s
         JOIN tbm_areas a ON a.code = s.area_code AND a.is_active
         WHERE s.seller_profile_id = {id} AND s.deleted_at IS NULL"
    )
    .select_as::<Row>()
    .await?;
    Ok(rows
        .into_iter()
        .filter_map(|row| {
            let distance = geo::distance_m(position, Coordinate::new(row.lat, row.lng).ok()?);
            (distance <= SAME_STALL_AREA_MAX_M).then_some((distance, row.area_code, row.area_name))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, code, name)| (code, name)))
}

/// Where an automatic area comes from (BUG-011 fallback chain).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AreaSource {
    /// Nearest village centroid (none are loaded yet: `tbm_areas` has no village coordinates).
    Kelurahan,
    /// Another spot of the same stall close by.
    TempatLain,
    /// Nearest district centroid.
    Kecamatan,
}

/// W14 panel: the area picked automatically for a point, and the automatic spot name (AT2-14).
#[derive(Debug, Clone, Serialize)]
pub struct AreaGuess {
    pub area_code: String,
    pub area_name: String,
    pub automatic_name: String,
    pub source: AreaSource,
}

/// AT2-14 with the BUG-011 fallbacks: nearest village (≤ 5 km) → "Dekat {kelurahan}"; else the
/// area of the stall's own spot ≤ 1 km away (name stays "Tempat jualan {n}"); else the nearest
/// district (≤ 10 km) → "Dekat {kecamatan}". `None` = no area, name "Tempat jualan {n}".
async fn resolve_area(
    position: Coordinate,
    stall: Option<u64>,
    active_count: usize,
) -> laravel::Result<Option<AreaGuess>> {
    if let Some(village) = nearest_area("KELURAHAN", position, VILLAGE_MAX_M).await? {
        return Ok(Some(AreaGuess {
            automatic_name: spots::fallback_name(Some(&village.name), active_count),
            area_code: village.code,
            area_name: village.name,
            source: AreaSource::Kelurahan,
        }));
    }
    if let Some(profile_id) = stall
        && let Some((code, name)) = same_stall_area(profile_id, position).await?
    {
        return Ok(Some(AreaGuess {
            automatic_name: spots::fallback_name(None, active_count),
            area_code: code,
            area_name: name,
            source: AreaSource::TempatLain,
        }));
    }
    Ok(nearest_area("KECAMATAN", position, DISTRICT_MAX_M)
        .await?
        .map(|district| AreaGuess {
            automatic_name: spots::fallback_name(Some(&district.name), active_count),
            area_code: district.code,
            area_name: district.name,
            source: AreaSource::Kecamatan,
        }))
}

/// The automatic name for a new spot: "Dekat {area}" for a village or district, "Tempat jualan
/// {n}" when the area only came from another spot of the stall (or there is none).
fn automatic_name(guess: Option<&AreaGuess>, active_count: usize) -> String {
    match guess {
        Some(guess) if guess.source != AreaSource::TempatLain => {
            spots::fallback_name(Some(&guess.area_name), active_count)
        }
        _ => spots::fallback_name(None, active_count),
    }
}
async fn area_exists(code: &str) -> laravel::Result<bool> {
    Ok(db::query!("SELECT 1 FROM tbm_areas WHERE code = {code} AND is_active")
        .scalar::<i32>()
        .await?
        .is_some())
}

fn decimal(value: f64) -> Decimal {
    format!("{value:.7}").parse::<Decimal>().unwrap_or_default()
}

async fn replace_schedule(spot_id: u64, entries: &[Entry]) -> laravel::Result<()> {
    SpotSchedule::query()
        .filter(SpotSchedule::seller_spot_id.eq(spot_id))
        .delete()
        .await?;
    for entry in entries {
        create!(SpotSchedule {
            seller_spot_id: spot_id,
            day_of_week: i16::from(entry.day()),
            start_time: civil(entry.start()),
            end_time: civil(entry.end()),
        })
        .await?;
    }
    Ok(())
}

async fn warnings_for(
    profile_id: u64,
    spot_id: Option<u64>,
    entries: &[Entry],
) -> laravel::Result<Vec<ScheduleWarning>> {
    let views = list(profile_id).await?;
    let all = entries_by_spot(profile_id).await?;
    let others: Vec<(i64, String, Vec<Entry>)> = views
        .iter()
        .filter(|view| Some(view.id) != spot_id)
        .map(|view| {
            let id = view.id as i64;
            (id, view.name.clone(), all.get(&id).cloned().unwrap_or_default())
        })
        .collect();
    let refs: Vec<OtherSpot<'_>> = others
        .iter()
        .map(|(id, name, entries)| OtherSpot { id: *id, name, entries })
        .collect();
    Ok(schedule::cross_spot_warnings(entries, &refs)
        .into_iter()
        .map(|warning| ScheduleWarning {
            day: warning.day,
            other_spot_id: warning.other_spot_id,
            other_spot_name: warning.other_spot_name.clone(),
            message: warning.message(),
        })
        .collect())
}

fn entries_json(entries: &[Entry]) -> serde_json::Value {
    json!(
        groups(entries)
            .into_iter()
            .map(|group| json!({ "days": group.days, "start": group.start, "end": group.end }))
            .collect::<Vec<_>>()
    )
}

fn round7(value: f64) -> f64 {
    (value * 1e7).round() / 1e7
}

/// Same rows regardless of the order they were typed or stored in.
fn same_schedule(a: &[Entry], b: &[Entry]) -> bool {
    let key = |entry: &Entry| (entry.day(), entry.start().minutes(), entry.end().minutes());
    let mut a: Vec<_> = a.iter().map(key).collect();
    let mut b: Vec<_> = b.iter().map(key).collect();
    a.sort_unstable();
    b.sort_unstable();
    a == b
}

/// BUG-016 / PLAN-02 §6: a saved schedule is audited as `schedule.replace` (with the spot id, so
/// the "Diubah Admin" mark covers it).
async fn record_schedule(
    actor: Actor<'_>,
    profile_id: u64,
    spot_id: u64,
    name: &str,
    before: &[Entry],
    after: &[Entry],
) -> laravel::Result<()> {
    lapak::record(Change {
        admin_id: actor.admin_id,
        profile_id,
        action: "schedule.replace",
        summary: format!(
            "Jadwal {name}: {} → {}",
            schedule::summary_label(before),
            schedule::summary_label(after)
        ),
        item: Some(("spot_id", spot_id)),
        details: json!({ "before": entries_json(before), "after": entries_json(after) }),
        ip: actor.ip,
    })
    .await
}

async fn spot_view(profile_id: u64, spot_id: u64) -> laravel::Result<Outcome<SpotView>> {
    Ok(list(profile_id)
        .await?
        .into_iter()
        .find(|spot| spot.id == spot_id)
        .ok_or(Rejection::NotFound))
}

pub use crate::services::catalog::Actor;

async fn store_photo(photo: Option<&Upload>) -> laravel::Result<Outcome<Option<media::Copies>>> {
    let Some(upload) = photo else {
        return Ok(Ok(None));
    };
    match media::store_copies(Folder::Spots, upload.bytes.clone()).await? {
        Ok(copies) => Ok(Ok(Some(copies))),
        Err(error) => Ok(Err(Rejection::field("photo", error.message(&upload.name)))),
    }
}

async fn discard(copies: Option<&media::Copies>) -> laravel::Result<()> {
    if let Some(copies) = copies {
        media::delete_now(copies.paths()).await?;
    }
    Ok(())
}

/// W14 "Tambah Tempat": the spot and its whole schedule in one save.
pub async fn create(profile: &SellerProfile, fields: &SpotFields, actor: Actor<'_>) -> laravel::Result<Outcome<Saved>> {
    let limits = Lapak::current();
    let checked = match check(fields) {
        Ok(checked) => checked,
        Err(errors) => return Ok(Err(Rejection::Invalid(errors))),
    };
    let area_code = match fields
        .area_code
        .as_deref()
        .map(str::trim)
        .filter(|code| !code.is_empty())
    {
        Some(code) if area_exists(code).await? => Some(code.to_owned()),
        Some(_) => return Ok(Err(Rejection::field("area_code", "Pilih daerah dari daftar."))),
        None => None,
    };
    let guess = resolve_area(checked.position, Some(profile.id), 0).await?;
    let radius = mangkal_radius_m().await?;
    let copies = match store_photo(fields.photo.as_ref()).await? {
        Ok(copies) => copies,
        Err(rejection) => return Ok(Err(rejection)),
    };

    let saved = db::transaction(async |_| {
        lapak::lock_profile(profile.id).await?;
        let existing = rule_spots(&list(profile.id).await?);
        let plan = match spots::plan_new_spot(
            &existing,
            checked.position,
            radius,
            limits.max_spots as usize,
            Creator::Admin,
        ) {
            Ok(plan) => plan,
            Err(SpotError::LimitReached) => return Ok(Err(Rejection::Limit(LIMIT_MESSAGE.to_owned()))),
            Err(error) => return Ok(Err(Rejection::field("name", error.message()))),
        };
        let NewSpotPlan::Create {
            primary, near_existing, ..
        } = plan
        else {
            return Ok(Err(Rejection::Limit(LIMIT_MESSAGE.to_owned())));
        };
        let name = match &checked.name {
            Some(name) => name.clone(),
            None => automatic_name(guess.as_ref(), existing.len()),
        };
        let make_primary = primary || fields.is_primary;
        if make_primary {
            update!(SellerSpot::query()
                .filter(SellerSpot::seller_profile_id.eq(profile.id))
                .filter(SellerSpot::is_primary.eq(true)) { is_primary: false })
            .await?;
        }
        let spot = create!(SellerSpot {
            seller_profile_id: profile.id,
            name: name.clone(),
            address: checked.address.clone(),
            landmark: checked.landmark.clone(),
            photo_public_path: copies.as_ref().map(|c| c.medium.clone()),
            photo_thumb_path: copies.as_ref().map(|c| c.small.clone()),
            lat: decimal(checked.position.lat()),
            lng: decimal(checked.position.lng()),
            area_code: area_code
                .clone()
                .or_else(|| guess.as_ref().map(|g| g.area_code.clone())),
            custom_area_name: checked.custom_area_name.clone(),
            is_primary: make_primary,
            source: SpotSource::Admin,
            created_by_admin_id: Some(actor.admin_id),
        })
        .await?;
        replace_schedule(spot.id, &checked.entries).await?;
        lapak::record(Change {
            admin_id: actor.admin_id,
            profile_id: profile.id,
            action: "spot.create",
            summary: format!("Menambah tempat {name} ({})", schedule::summary_label(&checked.entries)),
            item: Some(("spot_id", spot.id)),
            details: json!({
                "lat": checked.position.lat(),
                "lng": checked.position.lng(),
                "is_primary": make_primary,
                "schedules": entries_json(&checked.entries),
            }),
            ip: actor.ip,
        })
        .await?;
        if !checked.entries.is_empty() {
            record_schedule(actor, profile.id, spot.id, &name, &[], &checked.entries).await?;
        }
        lapak::notify_change(profile.user_id, Area::Spots).await?;
        Ok(Ok((spot.id, near_existing)))
    })
    .await;

    let (id, near) = match saved {
        Ok(Ok(done)) => done,
        Ok(Err(rejection)) => {
            discard(copies.as_ref()).await?;
            return Ok(Err(rejection));
        }
        Err(error) => {
            discard(copies.as_ref()).await?;
            return Err(error);
        }
    };
    let warnings = warnings_for(profile.id, Some(id), &checked.entries).await?;
    Ok(spot_view(profile.id, id).await?.map(|spot| Saved {
        spot,
        warnings,
        near_spot_id: near,
    }))
}

async fn find_locked(profile_id: u64, spot_id: u64) -> laravel::Result<Option<SellerSpot>> {
    SellerSpot::query()
        .filter(SellerSpot::id.eq(spot_id))
        .filter(SellerSpot::seller_profile_id.eq(profile_id))
        .filter(SellerSpot::deleted_at.is_null())
        .lock_for_update()
        .first()
        .await
}

/// W14 "Simpan Tempat" on an existing spot (E48 + E50 together). Admin may move the point
/// (KPT-164). A changed schedule does not touch the running session's `auto_end_at` (AT-10).
pub async fn update(
    profile: &SellerProfile,
    spot_id: u64,
    fields: &SpotFields,
    expected: Option<Timestamp>,
    actor: Actor<'_>,
) -> laravel::Result<Outcome<Saved>> {
    let checked = match check(fields) {
        Ok(checked) => checked,
        Err(errors) => return Ok(Err(Rejection::Invalid(errors))),
    };
    let area_code = match fields
        .area_code
        .as_deref()
        .map(str::trim)
        .filter(|code| !code.is_empty())
    {
        Some(code) if area_exists(code).await? => Some(code.to_owned()),
        Some(_) => return Ok(Err(Rejection::field("area_code", "Pilih daerah dari daftar."))),
        None => None,
    };
    let copies = match store_photo(fields.photo.as_ref()).await? {
        Ok(copies) => copies,
        Err(rejection) => return Ok(Err(rejection)),
    };
    let before_entries = entries_by_spot(profile.id)
        .await?
        .remove(&(spot_id as i64))
        .unwrap_or_default();
    let now = laravel::now().timestamp();

    let saved = db::transaction(async |_| {
        let Some(mut spot) = find_locked(profile.id, spot_id).await? else {
            return Ok(Err(Rejection::NotFound));
        };
        if version::check(expected, spot.updated_at).is_err() {
            return Ok(Err(Rejection::changed()));
        }
        let old_photo = [
            spot.photo_public_path.clone(),
            spot.photo_thumb_path.clone(),
            spot.photo_path.clone(),
        ];
        let (public_path, thumb_path, private_path, replaced) = match (&copies, fields.remove_photo) {
            (Some(copies), _) => (Some(copies.medium.clone()), Some(copies.small.clone()), None, true),
            (None, true) => (None, None, None, true),
            (None, false) => (
                spot.photo_public_path.clone(),
                spot.photo_thumb_path.clone(),
                spot.photo_path.clone(),
                false,
            ),
        };
        let name = checked.name.clone().unwrap_or_else(|| spot.name.clone());
        let next_area = area_code.clone().or(spot.area_code.clone());
        let next_primary = spot.is_primary || fields.is_primary;
        let before = json!({
            "name": spot.name,
            "lat": spot.lat.to_f64().map(round7),
            "lng": spot.lng.to_f64().map(round7),
            "landmark": spot.landmark,
            "address": spot.address,
            "area_code": spot.area_code,
            "custom_area_name": spot.custom_area_name,
            "is_primary": spot.is_primary,
        });
        let after = json!({
            "name": name,
            "lat": round7(checked.position.lat()),
            "lng": round7(checked.position.lng()),
            "landmark": checked.landmark,
            "address": checked.address,
            "area_code": next_area,
            "custom_area_name": checked.custom_area_name,
            "is_primary": next_primary,
        });
        let spot_changed = before != after || replaced;
        let schedule_changed = !same_schedule(&before_entries, &checked.entries);
        // BUG-015: saving an unchanged panel writes nothing (no audit, mark, or notification).
        if !spot_changed && !schedule_changed {
            return Ok(Ok(Vec::new()));
        }
        if fields.is_primary && !spot.is_primary {
            update!(SellerSpot::query()
                .filter(SellerSpot::seller_profile_id.eq(profile.id))
                .filter(SellerSpot::is_primary.eq(true)) { is_primary: false })
            .await?;
        }
        update!(spot {
            name: name.clone(),
            address: checked.address.clone(),
            landmark: checked.landmark.clone(),
            lat: decimal(checked.position.lat()),
            lng: decimal(checked.position.lng()),
            area_code: next_area,
            custom_area_name: checked.custom_area_name.clone(),
            photo_public_path: public_path,
            photo_thumb_path: thumb_path,
            photo_path: private_path,
            is_primary: next_primary,
            updated_at: now,
        })
        .await?;
        if spot_changed {
            lapak::record(Change {
                admin_id: actor.admin_id,
                profile_id: profile.id,
                action: "spot.update",
                summary: format!("Mengubah tempat {name}"),
                item: Some(("spot_id", spot.id)),
                details: json!({ "before": before, "after": after, "photo_replaced": replaced }),
                ip: actor.ip,
            })
            .await?;
        }
        if schedule_changed {
            replace_schedule(spot.id, &checked.entries).await?;
            record_schedule(actor, profile.id, spot.id, &name, &before_entries, &checked.entries).await?;
        }
        lapak::notify_change(profile.user_id, Area::Spots).await?;
        let stale: Vec<String> = if replaced {
            old_photo.iter().flatten().cloned().collect()
        } else {
            Vec::new()
        };
        Ok(Ok(stale))
    })
    .await;

    let stale = match saved {
        Ok(Ok(stale)) => stale,
        Ok(Err(rejection)) => {
            discard(copies.as_ref()).await?;
            return Ok(Err(rejection));
        }
        Err(error) => {
            discard(copies.as_ref()).await?;
            return Err(error);
        }
    };
    let (public, private): (Vec<String>, Vec<String>) = stale.into_iter().partition(|path| path.starts_with("media/"));
    // A spot original from PLAN-01 sat on the private disk; only stall originals are deleted by
    // the job, so spot originals are removed here right away once nothing points at them.
    if !private.is_empty() {
        let disk = laravel::storage::disk(crate::services::images::PRIVATE_DISK)?;
        for path in &private {
            disk.delete(path).await?;
        }
    }
    media::delete_later(public, Vec::new()).await?;
    let warnings = warnings_for(profile.id, Some(spot_id), &checked.entries).await?;
    Ok(spot_view(profile.id, spot_id).await?.map(|spot| Saved {
        spot,
        warnings,
        near_spot_id: None,
    }))
}

/// "Jadikan utama" (AT2-15).
pub async fn make_primary(
    profile: &SellerProfile,
    spot_id: u64,
    actor: Actor<'_>,
) -> laravel::Result<Outcome<SpotView>> {
    let saved = db::transaction(async |_| {
        let Some(spot) = find_locked(profile.id, spot_id).await? else {
            return Ok(Err(Rejection::NotFound));
        };
        if spot.is_primary {
            return Ok(Ok(()));
        }
        update!(SellerSpot::query()
            .filter(SellerSpot::seller_profile_id.eq(profile.id))
            .filter(SellerSpot::is_primary.eq(true)) { is_primary: false })
        .await?;
        update!(SellerSpot::query().filter(SellerSpot::id.eq(spot.id)) { is_primary: true }).await?;
        lapak::record(Change {
            admin_id: actor.admin_id,
            profile_id: profile.id,
            action: "spot.update",
            summary: format!("Menjadikan {} tempat utama", spot.name),
            item: Some(("spot_id", spot.id)),
            details: json!({ "is_primary": [false, true] }),
            ip: actor.ip,
        })
        .await?;
        lapak::notify_change(profile.user_id, Area::Spots).await?;
        Ok(Ok(()))
    })
    .await?;
    match saved {
        Ok(()) => spot_view(profile.id, spot_id).await,
        Err(rejection) => Ok(Err(rejection)),
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Deleted {
    pub name: String,
    /// AT2-15: the spot that became primary.
    pub new_primary: Option<String>,
}

/// AT2-16: soft delete unless the running Mangkal session stands here (409
/// `TEMPAT_SEDANG_DIPAKAI`). Files stay until a permanent delete (AT2-28).
pub async fn delete(profile: &SellerProfile, spot_id: u64, actor: Actor<'_>) -> laravel::Result<Outcome<Deleted>> {
    let now = laravel::now().timestamp();
    db::transaction(async |_| {
        lapak::lock_profile(profile.id).await?;
        let Some(spot) = find_locked(profile.id, spot_id).await? else {
            return Ok(Err(Rejection::NotFound));
        };
        if current_spot_id(profile.id).await? == Some(spot.id as i64) {
            return Ok(Err(Rejection::Conflict {
                code: SpotError::InUse.code(),
                message: IN_USE_MESSAGE.to_owned(),
            }));
        }
        update!(SellerSpot::query().filter(SellerSpot::id.eq(spot.id)) {
            deleted_at: Some(now),
            is_primary: false,
        })
        .await?;
        let mut new_primary = None;
        if spot.is_primary {
            let remaining = rule_spots(&list(profile.id).await?);
            if let Some(next) = spots::next_primary(&remaining) {
                let next = next as u64;
                update!(SellerSpot::query().filter(SellerSpot::id.eq(next)) { is_primary: true }).await?;
                new_primary = SellerSpot::find(next).await?.map(|spot| spot.name);
            }
        }
        lapak::record(Change {
            admin_id: actor.admin_id,
            profile_id: profile.id,
            action: "spot.delete",
            summary: format!("Menghapus tempat {}", spot.name),
            item: Some(("spot_id", spot.id)),
            details: json!({ "was_primary": spot.is_primary, "new_primary": new_primary }),
            ip: actor.ip,
        })
        .await?;
        lapak::notify_change(profile.user_id, Area::Spots).await?;
        Ok(Ok(Deleted {
            name: spot.name,
            new_primary,
        }))
    })
    .await
}

/// `GET /admin/areas/nearest`: the automatic area for a point; with `seller`, the stall's own
/// spots count for the fallback and the spot number in "Tempat jualan {n}".
pub async fn guess_area(lat: f64, lng: f64, seller: Option<u64>) -> laravel::Result<Option<AreaGuess>> {
    let Ok(position) = Coordinate::new(lat, lng) else {
        return Ok(None);
    };
    let active = match seller {
        Some(profile_id) => {
            SellerSpot::query()
                .filter(SellerSpot::seller_profile_id.eq(profile_id))
                .filter(SellerSpot::deleted_at.is_null())
                .count()
                .await? as usize
        }
        None => 0,
    };
    resolve_area(position, seller, active).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_times_are_tidied() {
        for (typed, tidy) in [
            ("1600", "16:00"),
            ("16", "16:00"),
            ("6", "06:00"),
            ("630", "06:30"),
            ("16.00", "16:00"),
            ("6:30", "06:30"),
        ] {
            assert_eq!(normalize_time(typed), tidy, "{typed}");
        }
    }

    fn row(days: &[u8], start: &str, end: &str) -> ScheduleInput {
        ScheduleInput {
            days: days.to_vec(),
            start: start.to_owned(),
            end: end.to_owned(),
        }
    }

    #[test]
    fn times_are_accepted_with_a_dot_or_one_hour_digit() {
        assert_eq!(normalize_time("16.00"), "16:00");
        assert_eq!(normalize_time("6:30"), "06:30");
        let entries = check_schedules(&[row(&[1, 2, 3, 4, 5], "16.00", "21.00")]).unwrap();
        assert_eq!(entries.len(), 5);
    }

    #[test]
    fn errors_point_at_the_row_or_the_whole_schedule() {
        let errors = check_schedules(&[row(&[1], "16:00", "21:00"), row(&[], "08:00", "09:00")]).unwrap_err();
        assert_eq!(
            errors,
            vec![("schedules.1.days".to_owned(), "Pilih minimal satu hari.".to_owned())]
        );
        let errors = check_schedules(&[row(&[1], "16:00", "16:00")]).unwrap_err();
        assert_eq!(errors[0].0, "schedules.0.start");
        let errors = check_schedules(&[row(&[1], "16:00", "21:00"), row(&[1], "20:00", "22:00")]).unwrap_err();
        assert_eq!(
            errors,
            vec![("schedules".to_owned(), "Jam bertumpuk pada hari Senin.".to_owned())]
        );
    }
}
