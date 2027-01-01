//! Selling sessions as the Admin portal sees and stops them (PLAN-02 §6 W05, AT2-36, AT2-50,
//! AT2-60, KPT-145, KPT-167). The transitions themselves are `domain::session`; this module loads
//! the running session, writes S4 in one transaction (session row, evidence event, live row,
//! profile status, inbox row, audit), and summarises sessions for W02/W03/W05.

use laravel::db;
use laravel::model::create;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::json;

use crate::domain::browse::SellingMode;
use crate::domain::geo::Coordinate;
use crate::domain::params::ParamSet;
use crate::domain::schedule::{self, Entry};
use crate::domain::seller::SellingStatus;
use crate::domain::session::{self, AutoEndBasis, EndReason, Live, Rules, SessionSpot};
use crate::domain::timezone::SellerTimezone;
use crate::models::{ClientApp, Notification};
use crate::services::lapak::{self, Outcome, Rejection};
use crate::services::settings;

pub const NOT_ACTIVE_CODE: &str = "SESI_TIDAK_AKTIF";
pub const NOT_ACTIVE_MESSAGE: &str = "Sesi sudah berakhir sebelumnya. Data sudah dimuat ulang.";

#[derive(Debug, db::FromRow)]
struct LiveRow {
    session_id: i64,
    started_at: Timestamp,
    start_mode: String,
    selling_status: String,
    delivery_available_now: bool,
    selling_mode: String,
    lat: f64,
    lng: f64,
    accuracy_m: Option<i16>,
    location_at: Timestamp,
    current_spot_id: Option<i64>,
    spot_name: Option<String>,
    spot_lat: Option<f64>,
    spot_lng: Option<f64>,
    left_spot_at: Option<Timestamp>,
    auto_end_at: Timestamp,
    reminded_at: Option<Timestamp>,
    last_device: Option<String>,
    updated_at: Timestamp,
    timezone: String,
}

async fn live_row(profile_id: u64, lock: bool) -> laravel::Result<Option<LiveRow>> {
    let id = i64::try_from(profile_id).unwrap_or_default();
    let query = if lock {
        db::query!(
            "SELECT l.session_id, s.started_at, s.start_mode, p.selling_status, p.delivery_available_now,
                    l.selling_mode, l.lat::float8 AS lat, l.lng::float8 AS lng, l.accuracy_m, l.location_at,
                    l.current_spot_id, sp.name AS spot_name, sp.lat::float8 AS spot_lat, sp.lng::float8 AS spot_lng,
                    l.left_spot_at, l.auto_end_at, l.reminded_at, l.last_device, l.updated_at, p.timezone
             FROM tbr_seller_live_positions l
             JOIN tbr_selling_sessions s ON s.id = l.session_id AND s.ended_at IS NULL
             JOIN tbm_seller_profiles p ON p.id = l.seller_profile_id
             LEFT JOIN tbm_seller_spots sp ON sp.id = l.current_spot_id
             WHERE l.seller_profile_id = {id}
             FOR UPDATE OF l"
        )
    } else {
        db::query!(
            "SELECT l.session_id, s.started_at, s.start_mode, p.selling_status, p.delivery_available_now,
                    l.selling_mode, l.lat::float8 AS lat, l.lng::float8 AS lng, l.accuracy_m, l.location_at,
                    l.current_spot_id, sp.name AS spot_name, sp.lat::float8 AS spot_lat, sp.lng::float8 AS spot_lng,
                    l.left_spot_at, l.auto_end_at, l.reminded_at, l.last_device, l.updated_at, p.timezone
             FROM tbr_seller_live_positions l
             JOIN tbr_selling_sessions s ON s.id = l.session_id AND s.ended_at IS NULL
             JOIN tbm_seller_profiles p ON p.id = l.seller_profile_id
             LEFT JOIN tbm_seller_spots sp ON sp.id = l.current_spot_id
             WHERE l.seller_profile_id = {id}"
        )
    };
    query.select_one_as::<LiveRow>().await
}

async fn spot_entries(spot_id: i64) -> laravel::Result<Vec<Entry>> {
    #[derive(db::FromRow)]
    struct Row {
        day_of_week: i16,
        start_time: laravel::time::civil::Time,
        end_time: laravel::time::civil::Time,
    }
    let rows = db::query!(
        "SELECT day_of_week, start_time, end_time FROM tbm_seller_spot_schedules WHERE seller_spot_id = {spot_id}"
    )
    .select_as::<Row>()
    .await?;
    let time = |t: laravel::time::civil::Time| crate::domain::params::TimeOfDay::hm(t.hour() as u16, t.minute() as u16);
    Ok(rows
        .into_iter()
        .filter_map(|row| {
            Entry::new(
                u8::try_from(row.day_of_week).ok()?,
                time(row.start_time),
                time(row.end_time),
            )
            .ok()
        })
        .collect())
}

fn point(lat: f64, lng: f64) -> Coordinate {
    Coordinate::new(lat, lng).unwrap_or_else(|_| Coordinate::new(0.0, 0.0).expect("origin is a coordinate"))
}

/// `auto_end_at` is stored without what it was computed from; AT2-53 says a Mangkal end follows
/// the schedule row covering the moment the spot was chosen (`location_at`).
fn basis(row: &LiveRow, entries: &[Entry], zone: SellerTimezone) -> AutoEndBasis {
    match SellingMode::parse(&row.selling_mode) {
        Some(SellingMode::Mangkal) if schedule::covering(entries, row.location_at, zone).is_some() => {
            AutoEndBasis::Schedule
        }
        Some(SellingMode::Mangkal) => AutoEndBasis::MangkalMax,
        _ => AutoEndBasis::Location,
    }
}

fn live_of(row: &LiveRow, entries: &[Entry]) -> Live {
    let zone = SellerTimezone::parse(&row.timezone).unwrap_or_default();
    Live {
        status: SellingStatus::parse(&row.selling_status).unwrap_or(SellingStatus::Berjualan),
        mode: SellingMode::parse(&row.selling_mode).unwrap_or(SellingMode::Keliling),
        position: point(row.lat, row.lng),
        accuracy_m: row.accuracy_m.and_then(|m| u16::try_from(m).ok()),
        location_at: row.location_at,
        spot: row.current_spot_id.map(|id| SessionSpot {
            id,
            position: point(row.spot_lat.unwrap_or(row.lat), row.spot_lng.unwrap_or(row.lng)),
        }),
        left_spot_at: row.left_spot_at,
        auto_end_at: row.auto_end_at,
        auto_end_basis: basis(row, entries, zone),
        reminded_at: row.reminded_at,
        delivery_available_now: row.delivery_available_now,
        last_device: row.last_device.clone(),
        updated_at: row.updated_at,
    }
}

async fn rules() -> laravel::Result<Rules> {
    let all = settings::all().await?;
    let set = settings::current_set(&all);
    Ok(Rules::from_params(&set)
        .unwrap_or_else(|| Rules::from_params(&ParamSet::defaults()).expect("default parameters")))
}

#[derive(Debug, Clone, Serialize)]
pub struct SpotRef {
    pub id: i64,
    pub name: Option<String>,
}

/// W05 "Sesi sekarang" (AT2-50/51, AT2-61: position only for Admin).
#[derive(Debug, Clone, Serialize)]
pub struct CurrentSession {
    pub session_id: i64,
    pub started_at: Timestamp,
    pub start_mode: String,
    /// `BERJUALAN` / `ISTIRAHAT`
    pub selling_status: &'static str,
    pub selling_status_label: &'static str,
    pub selling_mode: &'static str,
    pub selling_mode_label: &'static str,
    pub spot: Option<SpotRef>,
    pub lat: f64,
    pub lng: f64,
    pub accuracy_m: Option<i16>,
    pub location_at: Timestamp,
    pub last_device: Option<String>,
    pub left_spot_at: Option<Timestamp>,
    pub visible_to_buyers: bool,
    /// `LOKASI_LAMA` / `BELUM_JAWAB_PINDAH`
    pub hidden_reason: Option<&'static str>,
    pub delivery_available_now: bool,
    pub auto_end_at: Timestamp,
    /// `LOKASI` / `JADWAL` / `MANGKAL_MAKS`
    pub auto_end_basis: &'static str,
    /// The covering schedule row's end when `auto_end_basis = JADWAL` (HH:MM, stall time).
    pub schedule_end: Option<String>,
    pub reminded_at: Option<Timestamp>,
    /// Parameters the card's sentences quote (read now, AT-10 second sentence).
    pub rules: RulesView,
}

#[derive(Debug, Clone, Serialize)]
pub struct RulesView {
    pub hide_after_minutes: i64,
    pub left_spot_hide_minutes: i64,
    pub auto_end_minutes: i64,
    pub mangkal_max_hours: i64,
    pub reminder_minutes: i64,
}

pub async fn current(profile_id: u64) -> laravel::Result<Option<CurrentSession>> {
    let Some(row) = live_row(profile_id, false).await? else {
        return Ok(None);
    };
    let entries = match row.current_spot_id {
        Some(id) => spot_entries(id).await?,
        None => Vec::new(),
    };
    let rules = rules().await?;
    let live = live_of(&row, &entries);
    let now = laravel::now().timestamp();
    let visibility = session::visibility(&live, now, rules.hide);
    let zone = SellerTimezone::parse(&row.timezone).unwrap_or_default();
    let schedule_end = match live.auto_end_basis {
        AutoEndBasis::Schedule => {
            schedule::covering(&entries, row.location_at, zone).map(|o| o.entry.end().to_string())
        }
        _ => None,
    };
    Ok(Some(CurrentSession {
        session_id: row.session_id,
        started_at: row.started_at,
        start_mode: row.start_mode.clone(),
        selling_status: live.status.code(),
        selling_status_label: live.status.label(),
        selling_mode: live.mode.code(),
        selling_mode_label: live.mode.label(),
        spot: row.current_spot_id.map(|id| SpotRef {
            id,
            name: row.spot_name.clone(),
        }),
        lat: row.lat,
        lng: row.lng,
        accuracy_m: row.accuracy_m,
        location_at: row.location_at,
        last_device: row.last_device.clone(),
        left_spot_at: row.left_spot_at,
        visible_to_buyers: visibility.visible,
        hidden_reason: visibility.hidden_reason.map(|reason| reason.code()),
        delivery_available_now: row.delivery_available_now,
        auto_end_at: row.auto_end_at,
        auto_end_basis: live.auto_end_basis.code(),
        schedule_end,
        reminded_at: row.reminded_at,
        rules: RulesView {
            hide_after_minutes: rules.hide.stale_after_minutes,
            left_spot_hide_minutes: rules.hide.left_spot_after_minutes,
            auto_end_minutes: rules.auto_end_minutes,
            mangkal_max_hours: rules.mangkal_max_hours,
            reminder_minutes: session::REMINDER_MINUTES,
        },
    }))
}

/// One row of W05 "10 sesi terakhir".
#[derive(Debug, Clone, Serialize, db::FromRow)]
pub struct PastSession {
    pub id: i64,
    pub started_at: Timestamp,
    pub ended_at: Option<Timestamp>,
    pub start_mode: String,
    pub end_reason: Option<String>,
    /// `PEDAGANG` / `SISTEM` / `ADMIN`
    pub ended_by_type: Option<String>,
    pub ended_by_name: Option<String>,
    pub duration_minutes: i64,
    /// IANA zone of the session (times are shown in it).
    pub timezone: String,
}

pub async fn recent(profile_id: u64, limit: i64) -> laravel::Result<Vec<PastSession>> {
    let id = i64::try_from(profile_id).unwrap_or_default();
    let now = laravel::now().timestamp();
    db::query!(
        "SELECT s.id, s.started_at, s.ended_at, s.start_mode, s.end_reason, s.ended_by_type,
                a.name AS ended_by_name,
                (extract(epoch FROM (coalesce(s.ended_at, {now}) - s.started_at)) / 60)::int8 AS duration_minutes,
                s.timezone
         FROM tbr_selling_sessions s
         LEFT JOIN tbm_admins a ON s.ended_by_type = 'ADMIN' AND a.id = s.ended_by_id
         WHERE s.seller_profile_id = {id}
         ORDER BY s.started_at DESC, s.id DESC
         LIMIT {limit}"
    )
    .select_as::<PastSession>()
    .await
}

/// Closes the running session inside the caller's transaction (S4, AT2-35/36): session row,
/// evidence event, live row deleted, profile OFFLINE + `last_selling_mode`. `None` when the stall
/// was not selling. The caller has locked the profile row.
pub async fn close_in_transaction(
    profile_id: u64,
    reason: EndReason,
    actor_id: Option<u64>,
) -> laravel::Result<Option<i64>> {
    let Some(row) = live_row(profile_id, true).await? else {
        return Ok(None);
    };
    let entries = match row.current_spot_id {
        Some(id) => spot_entries(id).await?,
        None => Vec::new(),
    };
    let live = live_of(&row, &entries);
    let Some(stop) = session::stop(Some(&live), reason, None) else {
        return Ok(None);
    };
    let profile = i64::try_from(profile_id).unwrap_or_default();
    let session_id = row.session_id;
    let ended_by = stop.ended_by.code();
    let ended_by_id = actor_id.map(|id| id as i64).filter(|_| ended_by != "SISTEM");
    let code = reason.code();
    // The app clock, not the database clock, so the session and its evidence agree.
    let now = laravel::now().timestamp();
    db::query!(
        "UPDATE tbr_selling_sessions
         SET ended_at = greatest({now}, started_at), end_reason = {code}, ended_by_type = {ended_by}, ended_by_id = {ended_by_id}, updated_at = {now}
         WHERE id = {session_id} AND ended_at IS NULL"
    )
    .update()
    .await?;
    for event in &stop.events {
        let kind = event.kind.code();
        let (from, to) = (event.from, event.to);
        let spot_id = event.spot_id;
        let (lat, lng) = event.position.map(|p| (p.lat(), p.lng())).unzip();
        let actor_type = event.actor.code();
        let actor = ended_by_id;
        db::query!(
            "INSERT INTO tbh_selling_session_events
                 (session_id, seller_profile_id, kind, from_value, to_value, spot_id, lat, lng, actor_type, actor_id)
             VALUES ({session_id}, {profile}, {kind}, {from}, {to}, {spot_id},
                     {lat}::float8::numeric(10,7), {lng}::float8::numeric(10,7), {actor_type}, {actor})"
        )
        .insert()
        .await?;
    }
    db::query!("DELETE FROM tbr_seller_live_positions WHERE seller_profile_id = {profile}")
        .delete()
        .await?;
    let mode = stop.last_selling_mode.code();
    db::query!(
        "UPDATE tbm_seller_profiles
         SET selling_status = 'OFFLINE', delivery_available_now = false, last_selling_mode = {mode}, updated_at = {now}
         WHERE id = {profile}"
    )
    .update()
    .await?;
    Ok(Some(session_id))
}

/// KPT-145 "Hentikan sesi" from W05: S4 by Admin, lapak stays active, push
/// `SESI_DIHENTIKAN_ADMIN`, the optional note only in the audit row (KPT-167).
pub async fn stop_by_admin(
    profile_id: u64,
    user_id: u64,
    admin_id: u64,
    note: Option<&str>,
    ip: Option<&str>,
) -> laravel::Result<Outcome<i64>> {
    let note = note.map(str::trim).filter(|note| !note.is_empty()).map(str::to_owned);
    let stopped = db::transaction(async |_| {
        lapak::lock_profile(profile_id).await?;
        let Some(session_id) = close_in_transaction(profile_id, EndReason::AdminHentikan, Some(admin_id)).await? else {
            return Ok(None);
        };
        create!(Notification {
            user_id: user_id,
            app: ClientApp::Merchant,
            kind: "SESI_DIHENTIKAN_ADMIN",
            title: "Sesi jualan dihentikan Admin",
            body: "Hubungi Admin bila ada pertanyaan.",
            target: Some(json!({ "screen": "SELLER_HOME", "id": null })),
        })
        .await?;
        lapak::record(lapak::Change {
            admin_id,
            profile_id,
            action: "session.admin_stop",
            summary: "Menghentikan sesi jualan".to_owned(),
            item: Some(("session_id", session_id as u64)),
            details: json!({ "note": note, "end_reason": EndReason::AdminHentikan.code() }),
            ip,
        })
        .await?;
        Ok(Some(session_id))
    })
    .await?;

    Ok(stopped.ok_or(Rejection::Conflict {
        code: NOT_ACTIVE_CODE,
        message: NOT_ACTIVE_MESSAGE.to_owned(),
    }))
}

/// W02 "Sedang berjualan sekarang" and the ring "Pedagang aktif minggu ini".
#[derive(Debug, Clone, Serialize, db::FromRow)]
pub struct SellingCounts {
    pub total: i64,
    pub keliling: i64,
    pub mangkal: i64,
    pub resting: i64,
    /// TERVERIFIKASI stalls with ≥ 1 session started in the last 7 days.
    pub active_week: i64,
}

pub async fn counts(week_ago: Timestamp) -> laravel::Result<SellingCounts> {
    Ok(db::query!(
        "SELECT
           count(l.seller_profile_id) AS total,
           count(l.seller_profile_id) FILTER (WHERE l.selling_mode = 'KELILING') AS keliling,
           count(l.seller_profile_id) FILTER (WHERE l.selling_mode = 'MANGKAL') AS mangkal,
           count(l.seller_profile_id) FILTER (WHERE p.selling_status = 'ISTIRAHAT') AS resting,
           (SELECT count(DISTINCT s.seller_profile_id) FROM tbr_selling_sessions s
              JOIN tbm_seller_profiles q ON q.id = s.seller_profile_id
             WHERE s.started_at >= {week_ago} AND q.deleted_at IS NULL
               AND q.verification_status = 'TERVERIFIKASI') AS active_week
         FROM tbr_seller_live_positions l
         JOIN tbm_seller_profiles p ON p.id = l.seller_profile_id
         WHERE p.deleted_at IS NULL AND p.selling_status IN ('BERJUALAN', 'ISTIRAHAT')"
    )
    .select_one_as::<SellingCounts>()
    .await?
    .unwrap_or(SellingCounts {
        total: 0,
        keliling: 0,
        mangkal: 0,
        resting: 0,
        active_week: 0,
    }))
}

/// W02 map pins (Admin only, AT2-61): one per running session.
#[derive(Debug, Clone, Serialize, db::FromRow)]
pub struct LivePin {
    pub seller_id: i64,
    pub business_name: String,
    pub selling_status: String,
    pub selling_mode: String,
    pub lat: f64,
    pub lng: f64,
    pub location_at: Timestamp,
}

pub async fn pins(limit: i64) -> laravel::Result<Vec<LivePin>> {
    db::query!(
        "SELECT p.id AS seller_id, p.business_name, p.selling_status, l.selling_mode,
                l.lat::float8 AS lat, l.lng::float8 AS lng, l.location_at
         FROM tbr_seller_live_positions l
         JOIN tbm_seller_profiles p ON p.id = l.seller_profile_id
         WHERE p.deleted_at IS NULL AND p.selling_status IN ('BERJUALAN', 'ISTIRAHAT')
         ORDER BY l.location_at DESC
         LIMIT {limit}"
    )
    .select_as::<LivePin>()
    .await
}

/// DU2-4 `sesi:simulasi` (dev and tests only, never production): a running session as the
/// merchant app would leave it, so W02/W03/W05 can be checked before the app exists.
#[derive(Debug, Clone, Default)]
pub struct Simulation {
    /// Mangkal at this spot; `None` = Keliling at `position` (or the primary spot's point).
    pub spot_id: Option<u64>,
    pub position: Option<(f64, f64)>,
    pub resting: bool,
    /// How long ago the session started and the last location arrived.
    pub started_minutes_ago: i64,
    pub location_minutes_ago: i64,
    /// Mangkal only: left the spot's radius this long ago.
    pub left_spot_minutes_ago: Option<i64>,
}

pub async fn simulate(profile_id: u64, user_id: u64, simulation: &Simulation) -> laravel::Result<Outcome<i64>> {
    let profile = i64::try_from(profile_id).unwrap_or_default();
    let user = i64::try_from(user_id).unwrap_or_default();
    let spot_point = match simulation.spot_id {
        Some(spot_id) => {
            let spot = i64::try_from(spot_id).unwrap_or_default();
            #[derive(db::FromRow)]
            struct Point {
                lat: f64,
                lng: f64,
            }
            match db::query!(
                "SELECT lat::float8 AS lat, lng::float8 AS lng FROM tbm_seller_spots
                 WHERE id = {spot} AND seller_profile_id = {profile} AND deleted_at IS NULL"
            )
            .select_one_as::<Point>()
            .await?
            {
                Some(point) => Some((point.lat, point.lng)),
                None => return Ok(Err(Rejection::NotFound)),
            }
        }
        None => None,
    };
    let (lat, lng) = match (spot_point, simulation.position) {
        (Some(point), _) | (None, Some(point)) => point,
        (None, None) => (-7.7712, 110.3778),
    };
    let mode = if simulation.spot_id.is_some() {
        "MANGKAL"
    } else {
        "KELILING"
    };
    let spot = simulation.spot_id.map(|id| id as i64);
    let now = laravel::now().timestamp();
    let started_at = now - laravel::time::SignedDuration::from_mins(simulation.started_minutes_ago.max(0));
    let location_at = now - laravel::time::SignedDuration::from_mins(simulation.location_minutes_ago.max(0));
    let left_spot_at = simulation
        .left_spot_minutes_ago
        .filter(|_| spot.is_some())
        .map(|minutes| now - laravel::time::SignedDuration::from_mins(minutes.max(0)));
    let rules = rules().await?;
    let auto_end_at = if spot.is_some() {
        started_at + laravel::time::SignedDuration::from_hours(rules.mangkal_max_hours)
    } else {
        location_at + laravel::time::SignedDuration::from_mins(rules.auto_end_minutes)
    };
    let status = if simulation.resting { "ISTIRAHAT" } else { "BERJUALAN" };

    db::transaction(async |_| {
        lapak::lock_profile(profile_id).await?;
        if live_row(profile_id, true).await?.is_some() {
            return Ok(Err(Rejection::Conflict {
                code: "SESI_SUDAH_AKTIF",
                message: "Pedagang ini sudah sedang berjualan.".to_owned(),
            }));
        }
        let timezone = db::query!("SELECT timezone FROM tbm_seller_profiles WHERE id = {profile}")
            .scalar::<String>()
            .await?
            .unwrap_or_else(|| SellerTimezone::default().iana().to_owned());
        let session_id = db::query!(
            "INSERT INTO tbr_selling_sessions (seller_profile_id, started_at, start_lat, start_lng, start_mode, timezone)
             VALUES ({profile}, {started_at}, {lat}::float8::numeric(10,7), {lng}::float8::numeric(10,7), {mode}, {timezone})
             RETURNING id"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or_default();
        db::query!(
            "INSERT INTO tbh_selling_session_events (session_id, seller_profile_id, kind, to_value, spot_id, lat, lng, actor_type, actor_id, created_at)
             VALUES ({session_id}, {profile}, 'MULAI', {mode}, {spot}, {lat}::float8::numeric(10,7), {lng}::float8::numeric(10,7), 'PEDAGANG', {user}, {started_at})"
        )
        .insert()
        .await?;
        db::query!(
            "INSERT INTO tbr_seller_live_positions
                 (seller_profile_id, session_id, selling_mode, lat, lng, accuracy_m, location_at, current_spot_id,
                  left_spot_at, auto_end_at, last_device)
             VALUES ({profile}, {session_id}, {mode}, {lat}::float8::numeric(10,7), {lng}::float8::numeric(10,7), 12,
                     {location_at}, {spot}, {left_spot_at}, {auto_end_at}, 'Simulasi')"
        )
        .insert()
        .await?;
        db::query!(
            "UPDATE tbm_seller_profiles SET selling_status = {status}, last_selling_mode = {mode}, updated_at = {now}
             WHERE id = {profile}"
        )
        .update()
        .await?;
        if let Some(spot) = spot {
            db::query!("UPDATE tbm_seller_spots SET last_used_at = {started_at} WHERE id = {spot}")
                .update()
                .await?;
        }
        Ok(Ok(session_id))
    })
    .await
}
