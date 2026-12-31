//! Selling sessions (STATUS_FLOW §3 S1–S4, §3.1 M0–M4; PLAN-02 AT2-30..AT2-63, KPT-140..149).
//!
//! The only place that decides session transitions. Every command takes the running session as
//! loaded (`None` = OFFLINE) and returns the new state plus the evidence events (AT2-60); the
//! caller writes `tbm_seller_profiles.selling_status`, `tbr_seller_live_positions`,
//! `tbr_selling_sessions`, and `tbh_selling_session_events` in one transaction, locking the
//! profile row first (`SELECT … FOR UPDATE`) so two phones cannot both start a session.
//!
//! Status and mode stay as documented: no new status. Visibility, "Keliling sementara", and
//! `auto_end_at` are attributes.

use jiff::{SignedDuration, Timestamp};

pub use crate::domain::browse::SellingMode;
use crate::domain::browse::{self, HideRules, LiveSnapshot};
use crate::domain::geo::{Coordinate, distance_m};
use crate::domain::params::ParamSet;
use crate::domain::schedule::{self, Entry};
use crate::domain::seller::{Actor, SellerType, SellingStatus, VerificationStatus};
use crate::domain::spots::{self, Candidate};
use crate::domain::timezone::SellerTimezone;

/// AT2-40: at most one Keliling position per stall per 10 s (`LOCATION_MIN_INTERVAL_SECONDS`).
pub const MIN_LOCATION_INTERVAL_SECS: i64 = 10;
/// AT2-40: `recorded_at` more than 2 minutes ahead of the server clock is refused.
pub const MAX_FUTURE_SECS: i64 = 120;
/// AT2-55: reminder lead time (`SESSION_REMINDER_MINUTES`).
pub const REMINDER_MINUTES: i64 = 10;
/// AT2-62: positions from another phone within this window raise the "HP lain" hint.
pub const OTHER_DEVICE_WINDOW_SECS: i64 = 120;
/// KPT-146: `tbh_selling_session_events` retention (`SESSION_EVENT_RETENTION_DAYS`).
pub const EVENT_RETENTION_DAYS: i64 = 90;
/// H28: how long after a system/Admin stop Beranda still explains it.
pub const LAST_END_NOTICE_HOURS: i64 = 12;
/// Upper bound for `accuracy_m` (`smallint`).
pub const ACCURACY_MAX_M: u16 = 10_000;

/// The parameters a session reads at the moment of each event (AT-10: stored in `auto_end_at`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rules {
    /// `lokasi.mangkal_radius_m`
    pub radius_m: f64,
    /// `sesi.auto_selesai_menit`
    pub auto_end_minutes: i64,
    /// `sesi.mangkal_maks_jam`
    pub mangkal_max_hours: i64,
    /// `lokasi.sembunyi_menit`, `lokasi.pindah_sembunyi_menit`
    pub hide: HideRules,
    pub min_location_interval_secs: i64,
}

impl Rules {
    pub fn from_params(params: &ParamSet) -> Option<Self> {
        Some(Self {
            radius_m: params.number("lokasi.mangkal_radius_m")? as f64,
            auto_end_minutes: params.number("sesi.auto_selesai_menit")?,
            mangkal_max_hours: params.number("sesi.mangkal_maks_jam")?,
            hide: HideRules {
                stale_after_minutes: params.number("lokasi.sembunyi_menit")?,
                left_spot_after_minutes: params.number("lokasi.pindah_sembunyi_menit")?,
            },
            min_location_interval_secs: MIN_LOCATION_INTERVAL_SECS,
        })
    }
}

/// `tbr_selling_sessions.end_reason` (§4.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EndReason {
    Pedagang,
    PindahTempatBerhenti,
    AutoTanpaLokasi,
    AutoJadwalSelesai,
    AutoMangkalMaks,
    AdminNonaktif,
    AkunNonaktif,
    AdminHentikan,
}

impl EndReason {
    pub const ALL: [Self; 8] = [
        Self::Pedagang,
        Self::PindahTempatBerhenti,
        Self::AutoTanpaLokasi,
        Self::AutoJadwalSelesai,
        Self::AutoMangkalMaks,
        Self::AdminNonaktif,
        Self::AkunNonaktif,
        Self::AdminHentikan,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::Pedagang => "PEDAGANG",
            Self::PindahTempatBerhenti => "PINDAH_TEMPAT_BERHENTI",
            Self::AutoTanpaLokasi => "AUTO_TANPA_LOKASI",
            Self::AutoJadwalSelesai => "AUTO_JADWAL_SELESAI",
            Self::AutoMangkalMaks => "AUTO_MANGKAL_MAKS",
            Self::AdminNonaktif => "ADMIN_NONAKTIF",
            Self::AkunNonaktif => "AKUN_NONAKTIF",
            Self::AdminHentikan => "ADMIN_HENTIKAN",
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|reason| reason.code() == code)
    }

    /// `ended_by_type`
    pub fn ended_by(self) -> Actor {
        match self {
            Self::Pedagang | Self::PindahTempatBerhenti => Actor::Pedagang,
            Self::AutoTanpaLokasi | Self::AutoJadwalSelesai | Self::AutoMangkalMaks => Actor::Sistem,
            Self::AdminNonaktif | Self::AkunNonaktif | Self::AdminHentikan => Actor::Admin,
        }
    }

    pub fn event_kind(self) -> EventKind {
        match self.ended_by() {
            Actor::Pedagang => EventKind::Berhenti,
            Actor::Sistem => EventKind::AutoSelesai,
            Actor::Admin => EventKind::AdminHentikan,
        }
    }

    /// §8 push to the merchant app. V6 sends its own `PEDAGANG_DINONAKTIFKAN`; account
    /// deactivation signs the phone out.
    pub fn push_kind(self) -> Option<&'static str> {
        match self {
            Self::AutoTanpaLokasi | Self::AutoJadwalSelesai | Self::AutoMangkalMaks => Some("SESI_DIAKHIRI_OTOMATIS"),
            Self::AdminHentikan => Some("SESI_DIHENTIKAN_ADMIN"),
            _ => None,
        }
    }

    /// H28 text for stops the seller did not make; `None` for the seller's own.
    pub fn notice_text(self) -> Option<&'static str> {
        match self {
            Self::Pedagang | Self::PindahTempatBerhenti => None,
            Self::AutoTanpaLokasi => Some(
                "Sesi diakhiri otomatis karena lokasi Anda lama tidak terkirim. Tekan Mulai Jualan bila masih berjualan.",
            ),
            Self::AutoJadwalSelesai => Some("Sesi diakhiri otomatis setelah jadwal mangkal selesai."),
            Self::AutoMangkalMaks => Some("Sesi diakhiri otomatis karena sudah lama mangkal tanpa jadwal."),
            Self::AdminNonaktif => Some("Sesi dihentikan karena lapak Anda dinonaktifkan Admin."),
            Self::AkunNonaktif => Some("Sesi dihentikan karena akun Anda dinonaktifkan."),
            Self::AdminHentikan => Some("Sesi jualan dihentikan Admin. Hubungi Admin bila ada pertanyaan."),
        }
    }
}

/// E21 `last_session_end`: only while OFFLINE, for a stop by the system or Admin within
/// [`LAST_END_NOTICE_HOURS`].
pub fn last_end_notice(reason: EndReason, ended_at: Timestamp, now: Timestamp) -> Option<&'static str> {
    let recent = now.duration_since(ended_at) <= SignedDuration::from_hours(LAST_END_NOTICE_HOURS);
    reason.notice_text().filter(|_| recent)
}

/// `tbh_selling_session_events.kind` (AT2-60). Periodic positions are never events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EventKind {
    Mulai,
    Istirahat,
    Lanjut,
    Berhenti,
    GantiMode,
    TempatDipilih,
    KeluarRadius,
    KembaliRadius,
    JawabPindah,
    BisaAntar,
    AutoSelesai,
    AdminHentikan,
}

impl EventKind {
    pub fn code(self) -> &'static str {
        match self {
            Self::Mulai => "MULAI",
            Self::Istirahat => "ISTIRAHAT",
            Self::Lanjut => "LANJUT",
            Self::Berhenti => "BERHENTI",
            Self::GantiMode => "GANTI_MODE",
            Self::TempatDipilih => "TEMPAT_DIPILIH",
            Self::KeluarRadius => "KELUAR_RADIUS",
            Self::KembaliRadius => "KEMBALI_RADIUS",
            Self::JawabPindah => "JAWAB_PINDAH",
            Self::BisaAntar => "BISA_ANTAR",
            Self::AutoSelesai => "AUTO_SELESAI",
            Self::AdminHentikan => "ADMIN_HENTIKAN",
        }
    }
}

/// One evidence row. `actor_id` is the caller's (seller profile / admin id).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Event {
    pub kind: EventKind,
    pub from: Option<&'static str>,
    pub to: Option<&'static str>,
    pub spot_id: Option<i64>,
    pub position: Option<Coordinate>,
    pub actor: Actor,
}

impl Event {
    fn by_seller(kind: EventKind, position: Option<Coordinate>) -> Self {
        Self {
            kind,
            from: None,
            to: None,
            spot_id: None,
            position,
            actor: Actor::Pedagang,
        }
    }

    fn values(mut self, from: Option<&'static str>, to: Option<&'static str>) -> Self {
        self.from = from;
        self.to = to;
        self
    }

    fn spot(mut self, spot_id: i64) -> Self {
        self.spot_id = Some(spot_id);
        self
    }
}

/// KPT-146: events older than 90 days are deleted by J2-03.
pub fn event_expired(created_at: Timestamp, now: Timestamp) -> bool {
    now.duration_since(created_at) > SignedDuration::from_hours(24 * EVENT_RETENTION_DAYS)
}

/// What `auto_end_at` was computed from, so J2-01 can name the `end_reason` (AT2-52..54).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AutoEndBasis {
    /// Keliling: last position + `sesi.auto_selesai_menit`.
    Location,
    /// Mangkal at a schedule covering the moment the spot was chosen.
    Schedule,
    /// Mangkal without a covering schedule: + `sesi.mangkal_maks_jam`.
    MangkalMax,
}

impl AutoEndBasis {
    pub fn code(self) -> &'static str {
        match self {
            Self::Location => "LOKASI",
            Self::Schedule => "JADWAL",
            Self::MangkalMax => "MANGKAL_MAKS",
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        [Self::Location, Self::Schedule, Self::MangkalMax]
            .into_iter()
            .find(|basis| basis.code() == code)
    }

    pub fn end_reason(self) -> EndReason {
        match self {
            Self::Location => EndReason::AutoTanpaLokasi,
            Self::Schedule => EndReason::AutoJadwalSelesai,
            Self::MangkalMax => EndReason::AutoMangkalMaks,
        }
    }
}

/// E24 `trigger`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Trigger {
    GpsBerkala,
    Manual,
    GeofenceKeluar,
    GeofenceMasuk,
    AppDibuka,
}

impl Trigger {
    pub fn parse(code: &str) -> Option<Self> {
        match code {
            "GPS_BERKALA" => Some(Self::GpsBerkala),
            "MANUAL" => Some(Self::Manual),
            "GEOFENCE_KELUAR" => Some(Self::GeofenceKeluar),
            "GEOFENCE_MASUK" => Some(Self::GeofenceMasuk),
            "APP_DIBUKA" => Some(Self::AppDibuka),
            _ => None,
        }
    }

    fn is_geofence(self) -> bool {
        matches!(self, Self::GeofenceKeluar | Self::GeofenceMasuk)
    }
}

/// E25 `answer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MoveAnswer {
    MangkalDiSini,
    Keliling,
    Berhenti,
}

impl MoveAnswer {
    pub fn code(self) -> &'static str {
        match self {
            Self::MangkalDiSini => "MANGKAL_DI_SINI",
            Self::Keliling => "KELILING",
            Self::Berhenti => "BERHENTI",
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        [Self::MangkalDiSini, Self::Keliling, Self::Berhenti]
            .into_iter()
            .find(|answer| answer.code() == code)
    }
}

/// AT2-51 / KPT-144: why buyers cannot see the pin right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HiddenReason {
    LokasiLama,
    BelumJawabPindah,
}

impl HiddenReason {
    pub fn code(self) -> &'static str {
        match self {
            Self::LokasiLama => "LOKASI_LAMA",
            Self::BelumJawabPindah => "BELUM_JAWAB_PINDAH",
        }
    }

    pub fn text(self) -> &'static str {
        match self {
            Self::LokasiLama => "Pembeli belum bisa melihat Anda — lokasi belum terkirim. Ketuk Saya di sini sekarang",
            Self::BelumJawabPindah => "Pembeli belum bisa melihat Anda — jawab dulu: Anda pindah tempat?",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SessionError {
    /// 403 `BELUM_BISA_JUALAN` (AT2-31); the message comes from [`cannot_sell_message`].
    #[error("seller may not sell in this verification status")]
    CannotSell(VerificationStatus),
    /// 403 `AKUN_DINONAKTIFKAN`
    #[error("account deactivated")]
    AccountDeactivated,
    /// 409 `SESI_TIDAK_AKTIF`
    #[error("no running session")]
    NotActive,
    /// 409 `TRANSISI_TIDAK_SAH`: mode and delivery switches are hidden while resting.
    #[error("not available while resting")]
    Resting,
    /// 422 `errors.available`
    #[error("delivery is not enabled")]
    DeliveryDisabled,
    /// 422 `errors.recorded_at`
    #[error("recorded_at is in the future")]
    RecordedInFuture,
    /// 422 `errors.lat`
    #[error("position required")]
    PositionRequired,
    /// 422 `errors.lat`
    #[error("position outside the service area")]
    OutOfArea,
    /// 422 `errors.accuracy_m`
    #[error("accuracy out of range")]
    AccuracyInvalid,
}

impl SessionError {
    pub fn code(self) -> &'static str {
        match self {
            Self::CannotSell(_) => "BELUM_BISA_JUALAN",
            Self::AccountDeactivated => "AKUN_DINONAKTIFKAN",
            Self::NotActive => "SESI_TIDAK_AKTIF",
            Self::Resting => "TRANSISI_TIDAK_SAH",
            _ => "DATA_TIDAK_VALID",
        }
    }

    pub fn status(self) -> u16 {
        match self {
            Self::CannotSell(_) | Self::AccountDeactivated => 403,
            Self::NotActive | Self::Resting => 409,
            _ => 422,
        }
    }

    /// The `errors.<field>` key of a 422.
    pub fn field(self) -> Option<&'static str> {
        match self {
            Self::DeliveryDisabled => Some("available"),
            Self::RecordedInFuture => Some("recorded_at"),
            Self::PositionRequired | Self::OutOfArea => Some("lat"),
            Self::AccuracyInvalid => Some("accuracy_m"),
            _ => None,
        }
    }

    pub fn message(self) -> &'static str {
        match self {
            Self::CannotSell(status) => cannot_sell_message(status),
            Self::AccountDeactivated => "Akun Anda dinonaktifkan. Hubungi Admin.",
            Self::NotActive => "Anda sedang tidak berjualan.",
            Self::Resting => "Tekan Lanjut dulu.",
            Self::DeliveryDisabled => crate::domain::stall::DELIVERY_DISABLED_MESSAGE,
            Self::RecordedInFuture => "Waktu lokasi tidak valid.",
            Self::PositionRequired => "Lokasi wajib diisi.",
            Self::OutOfArea => "Lokasi di luar jangkauan layanan.",
            Self::AccuracyInvalid => "Akurasi lokasi tidak valid.",
        }
    }
}

/// AT2-31 messages. For NONAKTIF with a known reason use [`deactivated_message`] instead.
pub fn cannot_sell_message(status: VerificationStatus) -> &'static str {
    match status {
        VerificationStatus::MenungguVerifikasi => "Lapak Anda masih diperiksa Admin.",
        VerificationStatus::Ditolak => "Pendaftaran lapak Anda ditolak. Perbaiki data pendaftaran dulu.",
        VerificationStatus::Nonaktif => "Lapak Anda dinonaktifkan Admin. Hubungi Admin.",
        VerificationStatus::Terverifikasi => "Lapak Anda belum bisa berjualan.",
    }
}

/// "Lapak Anda dinonaktifkan Admin: {alasan}. Hubungi Admin."
pub fn deactivated_message(reason_label: &str) -> String {
    format!(
        "Lapak Anda dinonaktifkan Admin: {}. Hubungi Admin.",
        reason_label.trim().trim_end_matches('.')
    )
}

/// AT2-31, AT2-63: who may run a session.
pub fn check_can_sell(verification: VerificationStatus, account_active: bool) -> Result<(), SessionError> {
    if !account_active {
        return Err(SessionError::AccountDeactivated);
    }
    if !verification.can_start_selling() {
        return Err(SessionError::CannotSell(verification));
    }
    Ok(())
}

/// A position from the phone, checked against the service area (§7.1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fix {
    pub position: Coordinate,
    pub accuracy_m: Option<u16>,
}

impl Fix {
    pub fn parse(lat: f64, lng: f64, accuracy_m: Option<i64>) -> Result<Self, SessionError> {
        let inside = |value: f64, (min, max): (f64, f64)| value.is_finite() && (min..=max).contains(&value);
        if !inside(lat, browse::LAT_RANGE) || !inside(lng, browse::LNG_RANGE) {
            return Err(SessionError::OutOfArea);
        }
        let accuracy_m = accuracy_m
            .map(|value| {
                u16::try_from(value)
                    .ok()
                    .filter(|v| *v <= ACCURACY_MAX_M)
                    .ok_or(SessionError::AccuracyInvalid)
            })
            .transpose()?;
        let position = Coordinate::new(lat, lng)
            .map_err(|_| SessionError::OutOfArea)?
            .rounded();
        Ok(Self { position, accuracy_m })
    }

    /// E25/E27/E28: `lat` and `lng` together or not at all.
    pub fn parse_optional(
        lat: Option<f64>,
        lng: Option<f64>,
        accuracy_m: Option<i64>,
    ) -> Result<Option<Self>, SessionError> {
        match (lat, lng) {
            (None, None) => Ok(None),
            (Some(lat), Some(lng)) => Self::parse(lat, lng, accuracy_m).map(Some),
            _ => Err(SessionError::PositionRequired),
        }
    }
}

/// The spot a Mangkal session stands on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SessionSpot {
    pub id: i64,
    pub position: Coordinate,
}

/// A running session: `tbm_seller_profiles.selling_status` + `delivery_available_now` and the
/// `tbr_seller_live_positions` row.
#[derive(Debug, Clone, PartialEq)]
pub struct Live {
    pub status: SellingStatus,
    pub mode: SellingMode,
    /// Keliling: last GPS position; Mangkal: the spot's coordinates (BR-LOK-06).
    pub position: Coordinate,
    pub accuracy_m: Option<u16>,
    pub location_at: Timestamp,
    /// Mangkal only.
    pub spot: Option<SessionSpot>,
    pub left_spot_at: Option<Timestamp>,
    pub auto_end_at: Timestamp,
    pub auto_end_basis: AutoEndBasis,
    /// AT2-55: cleared whenever `auto_end_at` moves.
    pub reminded_at: Option<Timestamp>,
    pub delivery_available_now: bool,
    /// AT2-62: the token (phone) that last sent a position.
    pub last_device: Option<String>,
    pub updated_at: Timestamp,
}

impl Live {
    fn keliling(fix: Fix, at: Timestamp, now: Timestamp, rules: &Rules) -> Self {
        Self {
            status: SellingStatus::Berjualan,
            mode: SellingMode::Keliling,
            position: fix.position,
            accuracy_m: fix.accuracy_m,
            location_at: at,
            spot: None,
            left_spot_at: None,
            auto_end_at: at + SignedDuration::from_mins(rules.auto_end_minutes),
            auto_end_basis: AutoEndBasis::Location,
            reminded_at: None,
            delivery_available_now: false,
            last_device: None,
            updated_at: now,
        }
    }

    fn set_auto_end(&mut self, at: Timestamp, basis: AutoEndBasis) {
        if self.auto_end_at != at || self.auto_end_basis != basis {
            self.reminded_at = None;
        }
        self.auto_end_at = at;
        self.auto_end_basis = basis;
    }

    fn settle(&mut self, spot: &Candidate<'_>, now: Timestamp, zone: SellerTimezone, rules: &Rules) {
        self.mode = SellingMode::Mangkal;
        self.position = spot.position;
        self.accuracy_m = None;
        self.location_at = now;
        self.spot = Some(SessionSpot {
            id: spot.id,
            position: spot.position,
        });
        self.left_spot_at = None;
        let (at, basis) = mangkal_end(spot.schedule, now, zone, rules);
        self.set_auto_end(at, basis);
        self.updated_at = now;
    }

    fn snapshot(&self) -> LiveSnapshot {
        LiveSnapshot {
            mode: self.mode,
            position: self.position,
            location_at: self.location_at,
            left_spot_at: self.left_spot_at,
        }
    }
}

/// AT2-53/54: end of the covering schedule row + `sesi.auto_selesai_menit`, else now +
/// `sesi.mangkal_maks_jam`.
pub fn mangkal_end(
    schedule: &[Entry],
    now: Timestamp,
    zone: SellerTimezone,
    rules: &Rules,
) -> (Timestamp, AutoEndBasis) {
    match schedule::covering(schedule, now, zone) {
        Some(occurrence) => (
            occurrence.end + SignedDuration::from_mins(rules.auto_end_minutes),
            AutoEndBasis::Schedule,
        ),
        None => (
            now + SignedDuration::from_hours(rules.mangkal_max_hours),
            AutoEndBasis::MangkalMax,
        ),
    }
}

/// AT2-32, BR-LOK-09 (M0): the last session's mode; the first session follows the stall type.
pub fn initial_mode(last_selling_mode: Option<SellingMode>, seller_type: SellerType) -> SellingMode {
    last_selling_mode.unwrap_or(match seller_type {
        SellerType::Keliling => SellingMode::Keliling,
        SellerType::Mangkal | SellerType::Keduanya => SellingMode::Mangkal,
    })
}

/// The stall facts E22 needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stall {
    pub verification: VerificationStatus,
    pub account_active: bool,
    pub seller_type: SellerType,
    pub last_selling_mode: Option<SellingMode>,
    pub delivery_enabled: bool,
    /// After [`crate::domain::timezone::zone_on_start`] has been applied (AT2-33).
    pub zone: SellerTimezone,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Start {
    /// AT2-35: already BERJUALAN/ISTIRAHAT → 200 with the running session (`already_running`).
    AlreadyRunning,
    Started {
        live: Box<Live>,
        /// AT2-34, KPT-140: Mangkal was due but no spot is near, so the session runs as Keliling
        /// for now and E22 answers `needs_confirmation = JUALAN_DI_SINI`.
        temporary_keliling: bool,
        /// The spot chosen (update its `last_used_at`).
        spot_used: Option<i64>,
        events: Vec<Event>,
    },
}

/// S1 + M0 (E22).
pub fn start(
    stall: &Stall,
    running: Option<&Live>,
    fix: Fix,
    spots: &[Candidate<'_>],
    device: Option<&str>,
    now: Timestamp,
    rules: &Rules,
) -> Result<Start, SessionError> {
    check_can_sell(stall.verification, stall.account_active)?;
    if running.is_some() {
        return Ok(Start::AlreadyRunning);
    }

    let mut live = Live::keliling(fix, now, now, rules);
    live.delivery_available_now = stall.delivery_enabled;
    live.last_device = device.map(str::to_owned);

    let wanted = initial_mode(stall.last_selling_mode, stall.seller_type);
    let chosen = match wanted {
        SellingMode::Mangkal => spots::pick(spots, fix.position, rules.radius_m, now, stall.zone),
        SellingMode::Keliling => None,
    };
    if let Some(spot) = chosen {
        live.settle(spot, now, stall.zone, rules);
    }

    let mut events = vec![Event::by_seller(EventKind::Mulai, Some(fix.position)).values(None, Some(live.mode.code()))];
    if let Some(spot) = chosen {
        events.push(Event::by_seller(EventKind::TempatDipilih, Some(fix.position)).spot(spot.id));
    }

    Ok(Start::Started {
        temporary_keliling: wanted == SellingMode::Mangkal && chosen.is_none(),
        spot_used: chosen.map(|spot| spot.id),
        live: Box::new(live),
        events,
    })
}

/// The result of a command on a running session.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub live: Live,
    pub events: Vec<Event>,
    /// `false` = the target state was already reached (idempotent 200, nothing to write).
    pub changed: bool,
    /// A spot whose `last_used_at` must be set.
    pub spot_used: Option<i64>,
}

impl Change {
    fn unchanged(live: &Live) -> Self {
        Self {
            live: live.clone(),
            events: Vec::new(),
            changed: false,
            spot_used: None,
        }
    }
}

fn running(live: Option<&Live>) -> Result<&Live, SessionError> {
    live.ok_or(SessionError::NotActive)
}

/// S2 (E26). Mode, spot, and position updates stay (KPT-149).
pub fn take_break(live: Option<&Live>, now: Timestamp) -> Result<Change, SessionError> {
    let live = running(live)?;
    if live.status == SellingStatus::Istirahat {
        return Ok(Change::unchanged(live));
    }
    let mut next = live.clone();
    next.status = SellingStatus::Istirahat;
    next.updated_at = now;
    Ok(Change {
        events: vec![Event::by_seller(EventKind::Istirahat, Some(live.position))],
        live: next,
        changed: true,
        spot_used: None,
    })
}

/// S3 (E27), also "Masih jualan" from the reminder (AT2-55): Mangkal recomputes `auto_end_at`
/// from now with the current spot's schedule; Keliling with a position takes it as a fresh fix.
pub fn resume(
    live: Option<&Live>,
    fix: Option<Fix>,
    spot_schedule: &[Entry],
    zone: SellerTimezone,
    now: Timestamp,
    rules: &Rules,
) -> Result<Change, SessionError> {
    let live = running(live)?;
    let mut next = live.clone();
    let mut events = Vec::new();
    if live.status == SellingStatus::Istirahat {
        next.status = SellingStatus::Berjualan;
        events.push(Event::by_seller(
            EventKind::Lanjut,
            Some(fix.map_or(live.position, |f| f.position)),
        ));
    }
    match (live.mode, fix) {
        (SellingMode::Mangkal, _) => {
            let (at, basis) = mangkal_end(spot_schedule, now, zone, rules);
            next.set_auto_end(at, basis);
        }
        (SellingMode::Keliling, Some(fix)) => {
            next.position = fix.position;
            next.accuracy_m = fix.accuracy_m;
            next.location_at = now;
            next.set_auto_end(
                now + SignedDuration::from_mins(rules.auto_end_minutes),
                AutoEndBasis::Location,
            );
        }
        (SellingMode::Keliling, None) => {}
    }
    let changed = next != *live;
    if changed {
        next.updated_at = now;
    }
    Ok(Change {
        live: next,
        events,
        changed,
        spot_used: None,
    })
}

/// Why the mode changes: the segment control (BERJUALAN only) or the answer to "Anda pindah
/// tempat?" (allowed while resting too, since it answers the system's question).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    Segment,
    Answer,
}

/// E23 precondition: the segment control only works while BERJUALAN.
pub fn check_can_change_mode(live: Option<&Live>) -> Result<&Live, SessionError> {
    let live = running(live)?;
    if live.status == SellingStatus::Istirahat {
        return Err(SessionError::Resting);
    }
    Ok(live)
}

fn check_cause(live: Option<&Live>, cause: Cause) -> Result<&Live, SessionError> {
    match cause {
        Cause::Segment => check_can_change_mode(live),
        Cause::Answer => running(live),
    }
}

/// M2 (E23 `KELILING`, E25 `KELILING`): drop the spot, take the GPS position (AT2-39).
pub fn to_keliling(
    live: Option<&Live>,
    fix: Fix,
    cause: Cause,
    now: Timestamp,
    rules: &Rules,
) -> Result<Change, SessionError> {
    let live = check_cause(live, cause)?;
    if live.mode == SellingMode::Keliling && cause == Cause::Segment {
        return Ok(Change::unchanged(live));
    }
    let mut next = live.clone();
    next.mode = SellingMode::Keliling;
    next.position = fix.position;
    next.accuracy_m = fix.accuracy_m;
    next.location_at = now;
    next.spot = None;
    next.left_spot_at = None;
    next.set_auto_end(
        now + SignedDuration::from_mins(rules.auto_end_minutes),
        AutoEndBasis::Location,
    );
    next.updated_at = now;

    let mut events = Vec::new();
    if cause == Cause::Answer {
        events.push(
            Event::by_seller(EventKind::JawabPindah, Some(fix.position))
                .values(None, Some(MoveAnswer::Keliling.code())),
        );
    }
    if live.mode != SellingMode::Keliling {
        events.push(
            Event::by_seller(EventKind::GantiMode, Some(fix.position))
                .values(Some(live.mode.code()), Some(SellingMode::Keliling.code())),
        );
    }
    Ok(Change {
        live: next,
        events,
        changed: true,
        spot_used: None,
    })
}

/// M1 / M3 (E23 `MANGKAL` with a spot, E25 `MANGKAL_DI_SINI`): settle on `spot`, which the caller
/// resolved (owned spot from `spot_id`, [`spots::pick`], or a spot just created through
/// [`spots::plan_new_spot`]). Choosing the spot already in use from the segment is a no-op.
pub fn to_mangkal(
    live: Option<&Live>,
    spot: &Candidate<'_>,
    fix: Option<Fix>,
    cause: Cause,
    zone: SellerTimezone,
    now: Timestamp,
    rules: &Rules,
) -> Result<Change, SessionError> {
    let live = check_cause(live, cause)?;
    let same_spot = live.mode == SellingMode::Mangkal && live.spot.map(|s| s.id) == Some(spot.id);
    if same_spot && cause == Cause::Segment {
        return Ok(Change::unchanged(live));
    }
    let mut next = live.clone();
    next.settle(spot, now, zone, rules);

    let at = fix.map(|f| f.position).or(Some(spot.position));
    let mut events = Vec::new();
    if cause == Cause::Answer {
        events.push(Event::by_seller(EventKind::JawabPindah, at).values(None, Some(MoveAnswer::MangkalDiSini.code())));
    }
    if live.mode != SellingMode::Mangkal {
        events.push(
            Event::by_seller(EventKind::GantiMode, at)
                .values(Some(live.mode.code()), Some(SellingMode::Mangkal.code())),
        );
    }
    if !same_spot {
        events.push(Event::by_seller(EventKind::TempatDipilih, at).spot(spot.id));
    }
    Ok(Change {
        live: next,
        events,
        changed: true,
        spot_used: Some(spot.id),
    })
}

/// What E25 does for an answer.
#[derive(Debug, Clone, PartialEq)]
pub enum AnswerPlan {
    /// Already OFFLINE (an old notification): 200 with `session = null`.
    Offline,
    /// `BERHENTI` → S4 `PINDAH_TEMPAT_BERHENTI`.
    Stop(Stop),
    /// `KELILING` → M2.
    Keliling(Change),
    /// `MANGKAL_DI_SINI`: the caller picks a saved spot within the radius of `fix` or creates
    /// one with an automatic name (no sheet), then calls [`to_mangkal`] with [`Cause::Answer`].
    NeedsSpot(Fix),
}

/// E25 (AT2-44). Every answer clears `left_spot_at`, also when it was already clear.
pub fn answer_moved(
    live: Option<&Live>,
    answer: MoveAnswer,
    fix: Option<Fix>,
    now: Timestamp,
    rules: &Rules,
) -> Result<AnswerPlan, SessionError> {
    let Some(current) = live else {
        return Ok(AnswerPlan::Offline);
    };
    match answer {
        MoveAnswer::Berhenti => {
            let at = fix.map(|f| f.position);
            let mut stopped = stop(Some(current), EndReason::PindahTempatBerhenti, at).expect("session is running");
            stopped.events.insert(
                0,
                Event::by_seller(EventKind::JawabPindah, at.or(Some(current.position)))
                    .values(None, Some(answer.code())),
            );
            Ok(AnswerPlan::Stop(stopped))
        }
        MoveAnswer::Keliling => {
            let fix = fix.ok_or(SessionError::PositionRequired)?;
            to_keliling(live, fix, Cause::Answer, now, rules).map(AnswerPlan::Keliling)
        }
        MoveAnswer::MangkalDiSini => fix.map(AnswerPlan::NeedsSpot).ok_or(SessionError::PositionRequired),
    }
}

/// An E24 report.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LocationReport<'a> {
    pub fix: Fix,
    pub recorded_at: Option<Timestamp>,
    pub trigger: Trigger,
    pub device: Option<&'a str>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LocationOutcome {
    /// E24 `accepted`: `false` when ignored (too soon, older than the stored point, geofence report
    /// while Keliling, GPS jump while Mangkal) — never an error.
    pub accepted: bool,
    pub change: Change,
}

/// E24 (AT2-40..43). Works while resting too (KPT-149).
pub fn report_location(
    live: Option<&Live>,
    report: LocationReport<'_>,
    now: Timestamp,
    rules: &Rules,
) -> Result<LocationOutcome, SessionError> {
    let live = running(live)?;
    if report
        .recorded_at
        .is_some_and(|at| at.duration_since(now) > SignedDuration::from_secs(MAX_FUTURE_SECS))
    {
        return Err(SessionError::RecordedInFuture);
    }
    let ignored = |live: &Live| LocationOutcome {
        accepted: false,
        change: Change::unchanged(live),
    };

    let mut next = live.clone();
    let mut events = Vec::new();
    match live.mode {
        SellingMode::Keliling => {
            if report.trigger.is_geofence() {
                return Ok(ignored(live));
            }
            let recorded = report.recorded_at.unwrap_or(now).min(now);
            let too_soon = report.trigger != Trigger::Manual
                && now.duration_since(live.updated_at) < SignedDuration::from_secs(rules.min_location_interval_secs);
            if recorded <= live.location_at || too_soon {
                return Ok(ignored(live));
            }
            next.position = report.fix.position;
            next.accuracy_m = report.fix.accuracy_m;
            next.location_at = recorded;
            next.set_auto_end(
                recorded + SignedDuration::from_mins(rules.auto_end_minutes),
                AutoEndBasis::Location,
            );
        }
        SellingMode::Mangkal => {
            let Some(spot) = live.spot else {
                return Ok(ignored(live));
            };
            let distance = distance_m(spot.position, report.fix.position);
            let slack = rules.radius_m + f64::from(report.fix.accuracy_m.unwrap_or(0));
            let outside = distance > slack && report.trigger != Trigger::GeofenceMasuk;
            let inside = distance <= rules.radius_m || (report.trigger == Trigger::GeofenceMasuk && distance <= slack);
            if outside {
                if live.left_spot_at.is_none() {
                    next.left_spot_at = Some(now);
                    events.push(Event::by_seller(EventKind::KeluarRadius, Some(report.fix.position)).spot(spot.id));
                }
            } else if inside {
                if live.left_spot_at.is_some() {
                    next.left_spot_at = None;
                    events.push(Event::by_seller(EventKind::KembaliRadius, Some(report.fix.position)).spot(spot.id));
                }
            } else {
                return Ok(ignored(live));
            }
        }
    }
    next.last_device = report.device.map(str::to_owned).or(next.last_device);
    next.updated_at = now;
    Ok(LocationOutcome {
        accepted: true,
        change: Change {
            changed: true,
            live: next,
            events,
            spot_used: None,
        },
    })
}

/// E29 (AT2-30): only while BERJUALAN and when the stall delivers.
pub fn set_delivery_now(
    live: Option<&Live>,
    delivery_enabled: bool,
    available: bool,
    now: Timestamp,
) -> Result<Change, SessionError> {
    let live = check_can_change_mode(live)?;
    if available && !delivery_enabled {
        return Err(SessionError::DeliveryDisabled);
    }
    if live.delivery_available_now == available {
        return Ok(Change::unchanged(live));
    }
    let mut next = live.clone();
    next.delivery_available_now = available;
    next.updated_at = now;
    let text = |value: bool| if value { "true" } else { "false" };
    Ok(Change {
        events: vec![
            Event::by_seller(EventKind::BisaAntar, Some(live.position))
                .values(Some(text(live.delivery_available_now)), Some(text(available))),
        ],
        live: next,
        changed: true,
        spot_used: None,
    })
}

/// S4 + M4: close the session, delete the live row, remember the mode (AT2-35/36).
#[derive(Debug, Clone, PartialEq)]
pub struct Stop {
    pub end_reason: EndReason,
    pub ended_by: Actor,
    /// `tbm_seller_profiles.last_selling_mode` for the next M0.
    pub last_selling_mode: SellingMode,
    pub events: Vec<Event>,
}

/// `None` when already OFFLINE (E28 answers 200 anyway). `position` defaults to the last live one.
pub fn stop(live: Option<&Live>, reason: EndReason, position: Option<Coordinate>) -> Option<Stop> {
    let live = live?;
    let ended_by = reason.ended_by();
    let mut event =
        Event::by_seller(reason.event_kind(), position.or(Some(live.position))).values(None, Some(reason.code()));
    event.actor = ended_by;
    event.spot_id = live.spot.map(|s| s.id);
    Some(Stop {
        end_reason: reason,
        ended_by,
        last_selling_mode: live.mode,
        events: vec![event],
    })
}

/// J2-01: the reason to close a session whose `auto_end_at` has passed.
pub fn auto_end_due(live: &Live, now: Timestamp) -> Option<EndReason> {
    (live.auto_end_at < now).then(|| live.auto_end_basis.end_reason())
}

/// J2-02 (AT2-55): once per `auto_end_at`, in the 10 minutes before it.
pub fn reminder_due(live: &Live, now: Timestamp) -> bool {
    live.reminded_at.is_none()
        && now < live.auto_end_at
        && live.auto_end_at.duration_since(now) <= SignedDuration::from_mins(REMINDER_MINUTES)
}

/// `SESI_AKAN_BERAKHIR` push (§8): title and body, the time in the stall's zone.
pub fn reminder_text(live: &Live, spot_name: Option<&str>, zone: SellerTimezone) -> (&'static str, String) {
    let at = zone.local(live.auto_end_at);
    let clock = format!("{:02}.{:02}", at.hour(), at.minute());
    let body = match (live.mode, spot_name) {
        (SellingMode::Mangkal, Some(name)) => format!("Sesi di {name} berakhir pukul {clock}."),
        (SellingMode::Mangkal, None) => format!("Sesi berakhir pukul {clock}."),
        (SellingMode::Keliling, _) => format!("Lokasi Anda belum terkirim. Sesi berakhir pukul {clock}."),
    };
    ("Masih berjualan?", body)
}

/// E21/E24 visibility (AT2-50/51), the same rule buyers get from [`browse::is_live`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Visibility {
    pub visible: bool,
    pub hidden_reason: Option<HiddenReason>,
    /// `pending_question = PINDAH_TEMPAT` while Mangkal and outside the radius, unanswered.
    pub pending_move_question: bool,
}

pub fn visibility(live: &Live, now: Timestamp, hide: HideRules) -> Visibility {
    let visible = browse::is_live(live.status, Some(&live.snapshot()), hide, now);
    let hidden_reason = (!visible).then_some(match live.mode {
        SellingMode::Keliling => HiddenReason::LokasiLama,
        SellingMode::Mangkal => HiddenReason::BelumJawabPindah,
    });
    Visibility {
        visible,
        hidden_reason,
        pending_move_question: live.mode == SellingMode::Mangkal && live.left_spot_at.is_some(),
    }
}

/// Seller-side `status_text`.
pub fn status_text(live: &Live, spot_name: Option<&str>) -> String {
    match (live.status, live.mode, spot_name) {
        (SellingStatus::Istirahat, _, _) => "Sedang istirahat".to_owned(),
        (_, SellingMode::Keliling, _) => "Sedang keliling".to_owned(),
        (_, SellingMode::Mangkal, Some(name)) => format!("Sedang mangkal di {name}"),
        (_, SellingMode::Mangkal, None) => "Sedang mangkal".to_owned(),
    }
}

/// AT2-30: the switch shows only when the stall delivers and is not resting.
pub fn delivery_toggle_visible(live: &Live, delivery_enabled: bool) -> bool {
    delivery_enabled && live.status == SellingStatus::Berjualan
}

/// AT2-62: "Lapak ini juga sedang dibuka di HP lain".
pub fn other_device_active(live: &Live, this_device: &str, now: Timestamp) -> bool {
    live.last_device.as_deref().is_some_and(|device| device != this_device)
        && now.duration_since(live.location_at.max(live.updated_at))
            <= SignedDuration::from_secs(OTHER_DEVICE_WINDOW_SECS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::schedule::{RowInput, parse_rows};

    fn ts(text: &str) -> Timestamp {
        text.parse().unwrap()
    }

    /// Wall clock in WIB; 2027-01-04 is a Monday.
    fn wib(local: &str) -> Timestamp {
        ts(&format!("{local}:00+07:00"))
    }

    fn rules() -> Rules {
        Rules::from_params(&ParamSet::defaults()).unwrap()
    }

    const BASE: (f64, f64) = (-6.9, 107.6);

    fn at(north_m: f64) -> Coordinate {
        Coordinate::new(BASE.0 + north_m / 111_195.0, BASE.1).unwrap()
    }

    fn fix(north_m: f64, accuracy: Option<u16>) -> Fix {
        Fix {
            position: at(north_m),
            accuracy_m: accuracy,
        }
    }

    fn stall(seller_type: SellerType, last: Option<SellingMode>) -> Stall {
        Stall {
            verification: VerificationStatus::Terverifikasi,
            account_active: true,
            seller_type,
            last_selling_mode: last,
            delivery_enabled: true,
            zone: SellerTimezone::Wib,
        }
    }

    fn started(result: Result<Start, SessionError>) -> (Live, bool, Option<i64>, Vec<Event>) {
        match result.unwrap() {
            Start::Started {
                live,
                temporary_keliling,
                spot_used,
                events,
            } => (*live, temporary_keliling, spot_used, events),
            Start::AlreadyRunning => panic!("expected a new session"),
        }
    }

    fn kinds(events: &[Event]) -> Vec<&'static str> {
        events.iter().map(|e| e.kind.code()).collect()
    }

    fn keliling_session(now: Timestamp) -> Live {
        started(start(
            &stall(SellerType::Keliling, None),
            None,
            fix(0.0, Some(10)),
            &[],
            None,
            now,
            &rules(),
        ))
        .0
    }

    fn mangkal_session(now: Timestamp) -> Live {
        let spot = Candidate {
            id: 210,
            position: at(0.0),
            is_primary: true,
            schedule: &[],
        };
        started(start(
            &stall(SellerType::Mangkal, None),
            None,
            fix(30.0, None),
            &[spot],
            None,
            now,
            &rules(),
        ))
        .0
    }

    #[test]
    fn rules_come_from_the_parameter_defaults() {
        let r = rules();
        assert_eq!((r.radius_m, r.auto_end_minutes, r.mangkal_max_hours), (150.0, 60, 12));
        assert_eq!((r.hide.stale_after_minutes, r.hide.left_spot_after_minutes), (10, 5));
    }

    #[test]
    fn only_verified_active_sellers_can_start() {
        // U2-20.
        let now = wib("2027-01-04T07:00");
        let mut s = stall(SellerType::Keliling, None);
        for status in [
            VerificationStatus::MenungguVerifikasi,
            VerificationStatus::Ditolak,
            VerificationStatus::Nonaktif,
        ] {
            s.verification = status;
            let error = start(&s, None, fix(0.0, None), &[], None, now, &rules()).unwrap_err();
            assert_eq!((error.status(), error.code()), (403, "BELUM_BISA_JUALAN"), "{status:?}");
        }
        assert_eq!(
            SessionError::CannotSell(VerificationStatus::MenungguVerifikasi).message(),
            "Lapak Anda masih diperiksa Admin."
        );
        s.verification = VerificationStatus::Terverifikasi;
        s.account_active = false;
        let error = start(&s, None, fix(0.0, None), &[], None, now, &rules()).unwrap_err();
        assert_eq!((error.status(), error.code()), (403, "AKUN_DINONAKTIFKAN"));
        assert_eq!(
            deactivated_message("Melanggar aturan."),
            "Lapak Anda dinonaktifkan Admin: Melanggar aturan. Hubungi Admin."
        );
    }

    #[test]
    fn starting_twice_returns_the_running_session() {
        // U2-21, AT2-35.
        let now = wib("2027-01-04T07:00");
        let live = keliling_session(now);
        let again = start(
            &stall(SellerType::Keliling, None),
            Some(&live),
            fix(0.0, None),
            &[],
            None,
            now,
            &rules(),
        );
        assert_eq!(again, Ok(Start::AlreadyRunning));
    }

    #[test]
    fn keliling_start_sets_position_and_auto_end() {
        let now = wib("2027-01-04T07:00");
        let (live, temporary, spot, events) = started(start(
            &stall(SellerType::Keliling, None),
            None,
            fix(0.0, Some(8)),
            &[],
            Some("tok-1"),
            now,
            &rules(),
        ));
        assert_eq!(
            (live.status, live.mode, temporary, spot),
            (SellingStatus::Berjualan, SellingMode::Keliling, false, None)
        );
        assert_eq!(live.auto_end_at, wib("2027-01-04T08:00"));
        assert_eq!(live.auto_end_basis, AutoEndBasis::Location);
        assert_eq!(live.accuracy_m, Some(8));
        assert_eq!(live.last_device.as_deref(), Some("tok-1"));
        assert_eq!(kinds(&events), vec!["MULAI"]);
        assert_eq!(events[0].to, Some("KELILING"));
        assert_eq!(events[0].position, Some(at(0.0)));
    }

    #[test]
    fn delivery_now_is_reset_to_delivery_enabled_on_every_start() {
        // U2-25, AT2-22.
        let now = wib("2027-01-04T07:00");
        let mut s = stall(SellerType::Keliling, None);
        assert!(keliling_session(now).delivery_available_now);
        s.delivery_enabled = false;
        let (live, ..) = started(start(&s, None, fix(0.0, None), &[], None, now, &rules()));
        assert!(!live.delivery_available_now);
    }

    #[test]
    fn mangkal_start_uses_a_spot_within_the_radius() {
        // U2-22: KEDUANYA, spot 120 m away.
        let now = wib("2027-01-04T08:00");
        let spot = Candidate {
            id: 210,
            position: at(120.0),
            is_primary: false,
            schedule: &[],
        };
        let (live, temporary, used, events) = started(start(
            &stall(SellerType::Keduanya, None),
            None,
            fix(0.0, None),
            &[spot],
            None,
            now,
            &rules(),
        ));
        assert_eq!((live.mode, temporary, used), (SellingMode::Mangkal, false, Some(210)));
        assert_eq!(
            live.position,
            at(120.0),
            "BR-LOK-06: the spot's coordinates, not raw GPS"
        );
        assert_eq!(live.spot.map(|s| s.id), Some(210));
        // U2-39: no schedule at 08:00 → 20:00.
        assert_eq!(live.auto_end_at, wib("2027-01-04T20:00"));
        assert_eq!(live.auto_end_basis, AutoEndBasis::MangkalMax);
        assert_eq!(kinds(&events), vec!["MULAI", "TEMPAT_DIPILIH"]);
        assert_eq!(events[1].spot_id, Some(210));
    }

    #[test]
    fn mangkal_without_a_nearby_spot_runs_as_temporary_keliling() {
        // U2-23, KPT-140.
        let now = wib("2027-01-04T08:00");
        let far = Candidate {
            id: 210,
            position: at(900.0),
            is_primary: true,
            schedule: &[],
        };
        let (live, temporary, used, _) = started(start(
            &stall(SellerType::Mangkal, None),
            None,
            fix(0.0, None),
            &[far],
            None,
            now,
            &rules(),
        ));
        assert_eq!((live.mode, temporary, used), (SellingMode::Keliling, true, None));
        assert!(visibility(&live, now, rules().hide).visible, "the pin shows at once");
    }

    #[test]
    fn the_last_mode_wins_over_the_stall_type() {
        // U2-24.
        assert_eq!(
            initial_mode(Some(SellingMode::Keliling), SellerType::Mangkal),
            SellingMode::Keliling
        );
        assert_eq!(initial_mode(None, SellerType::Keliling), SellingMode::Keliling);
        assert_eq!(initial_mode(None, SellerType::Keduanya), SellingMode::Mangkal);
        assert_eq!(
            initial_mode(Some(SellingMode::Mangkal), SellerType::Keliling),
            SellingMode::Mangkal
        );
    }

    #[test]
    fn scheduled_mangkal_ends_an_hour_after_the_row() {
        // U2-39: 16:00–21:00 chosen at 17:00 → 22:00; Sat 18:00–02:00 chosen at 23:00 → Sun 03:00.
        let r = rules();
        let weekdays = parse_rows(&[RowInput {
            days: &[1, 2, 3, 4, 5],
            start: "16:00",
            end: "21:00",
        }])
        .unwrap();
        assert_eq!(
            mangkal_end(&weekdays, wib("2027-01-04T17:00"), SellerTimezone::Wib, &r),
            (wib("2027-01-04T22:00"), AutoEndBasis::Schedule)
        );
        let saturday = parse_rows(&[RowInput {
            days: &[6],
            start: "18:00",
            end: "02:00",
        }])
        .unwrap();
        assert_eq!(
            mangkal_end(&saturday, wib("2027-01-02T23:00"), SellerTimezone::Wib, &r),
            (wib("2027-01-03T03:00"), AutoEndBasis::Schedule)
        );
        // Outside the schedule → treated as no schedule.
        assert_eq!(
            mangkal_end(&weekdays, wib("2027-01-04T08:00"), SellerTimezone::Wib, &r),
            (wib("2027-01-04T20:00"), AutoEndBasis::MangkalMax)
        );
    }

    #[test]
    fn auto_end_uses_the_parameter_value_at_the_time() {
        // U2-40: a later parameter change does not move a stored `auto_end_at`.
        let now = wib("2027-01-04T08:00");
        let live = mangkal_session(now);
        let mut params = ParamSet::defaults();
        params.set("sesi.mangkal_maks_jam", &serde_json::json!(4)).unwrap();
        let changed = Rules::from_params(&params).unwrap();
        assert_eq!(live.auto_end_at, wib("2027-01-04T20:00"));
        let (later, _) = mangkal_end(&[], now, SellerTimezone::Wib, &changed);
        assert_eq!(later, wib("2027-01-04T12:00"));
    }

    #[test]
    fn break_and_resume_keep_mode_and_are_idempotent() {
        // U2-27.
        let now = wib("2027-01-04T08:00");
        let live = mangkal_session(now);
        let rest = take_break(Some(&live), now).unwrap();
        assert_eq!(
            (rest.live.status, rest.live.mode, rest.changed),
            (SellingStatus::Istirahat, SellingMode::Mangkal, true)
        );
        assert_eq!(kinds(&rest.events), vec!["ISTIRAHAT"]);
        let again = take_break(Some(&rest.live), now).unwrap();
        assert!(!again.changed && again.events.is_empty());

        let back = resume(Some(&rest.live), None, &[], SellerTimezone::Wib, now, &rules()).unwrap();
        assert_eq!(
            (back.live.status, back.live.mode),
            (SellingStatus::Berjualan, SellingMode::Mangkal)
        );
        assert_eq!(kinds(&back.events), vec!["LANJUT"]);
        assert_eq!(take_break(None, now), Err(SessionError::NotActive));
        assert_eq!(
            resume(None, None, &[], SellerTimezone::Wib, now, &rules()),
            Err(SessionError::NotActive)
        );
    }

    #[test]
    fn masih_jualan_extends_a_mangkal_session() {
        // AT2-55: E27 while already BERJUALAN recomputes from now.
        let live = mangkal_session(wib("2027-01-04T08:00"));
        let later = wib("2027-01-04T19:55");
        let extended = resume(Some(&live), None, &[], SellerTimezone::Wib, later, &rules()).unwrap();
        assert!(extended.changed && extended.events.is_empty());
        assert_eq!(extended.live.auto_end_at, wib("2027-01-05T07:55"));
    }

    #[test]
    fn resume_with_a_position_refreshes_keliling() {
        let live = keliling_session(wib("2027-01-04T07:00"));
        let later = wib("2027-01-04T07:50");
        let next = resume(
            Some(&live),
            Some(fix(500.0, Some(5))),
            &[],
            SellerTimezone::Wib,
            later,
            &rules(),
        )
        .unwrap();
        assert_eq!(
            (next.live.position, next.live.auto_end_at),
            (at(500.0), wib("2027-01-04T08:50"))
        );
        let same = resume(Some(&live), None, &[], SellerTimezone::Wib, later, &rules()).unwrap();
        assert!(!same.changed);
    }

    #[test]
    fn segment_changes_need_a_berjualan_session() {
        // U2-28.
        let now = wib("2027-01-04T08:00");
        let spot = Candidate {
            id: 1,
            position: at(0.0),
            is_primary: false,
            schedule: &[],
        };
        assert_eq!(
            to_keliling(None, fix(0.0, None), Cause::Segment, now, &rules()),
            Err(SessionError::NotActive)
        );
        assert_eq!(
            to_mangkal(None, &spot, None, Cause::Segment, SellerTimezone::Wib, now, &rules()),
            Err(SessionError::NotActive)
        );
        let resting = take_break(Some(&keliling_session(now)), now).unwrap().live;
        let error = to_mangkal(
            Some(&resting),
            &spot,
            None,
            Cause::Segment,
            SellerTimezone::Wib,
            now,
            &rules(),
        )
        .unwrap_err();
        assert_eq!(
            (error, error.status(), error.code()),
            (SessionError::Resting, 409, "TRANSISI_TIDAK_SAH")
        );
        assert_eq!(
            set_delivery_now(Some(&resting), true, true, now),
            Err(SessionError::Resting)
        );
        assert_eq!(set_delivery_now(None, true, true, now), Err(SessionError::NotActive));
    }

    #[test]
    fn switching_to_mangkal_and_back() {
        let now = wib("2027-01-04T08:00");
        let live = keliling_session(now);
        let spot = Candidate {
            id: 7,
            position: at(40.0),
            is_primary: false,
            schedule: &[],
        };
        let mangkal = to_mangkal(
            Some(&live),
            &spot,
            Some(fix(0.0, None)),
            Cause::Segment,
            SellerTimezone::Wib,
            now,
            &rules(),
        )
        .unwrap();
        assert_eq!(
            (mangkal.live.mode, mangkal.live.position, mangkal.spot_used),
            (SellingMode::Mangkal, at(40.0), Some(7))
        );
        assert_eq!(kinds(&mangkal.events), vec!["GANTI_MODE", "TEMPAT_DIPILIH"]);
        assert_eq!(
            (mangkal.events[0].from, mangkal.events[0].to),
            (Some("KELILING"), Some("MANGKAL"))
        );

        let same = to_mangkal(
            Some(&mangkal.live),
            &spot,
            None,
            Cause::Segment,
            SellerTimezone::Wib,
            now,
            &rules(),
        )
        .unwrap();
        assert!(!same.changed);

        let later = wib("2027-01-04T09:00");
        let keliling = to_keliling(
            Some(&mangkal.live),
            fix(300.0, Some(9)),
            Cause::Segment,
            later,
            &rules(),
        )
        .unwrap();
        assert_eq!(
            (keliling.live.mode, keliling.live.spot, keliling.live.left_spot_at),
            (SellingMode::Keliling, None, None)
        );
        assert_eq!(keliling.live.position, at(300.0));
        assert_eq!(keliling.live.auto_end_at, wib("2027-01-04T10:00"));
        assert_eq!(kinds(&keliling.events), vec!["GANTI_MODE"]);
        assert!(
            !to_keliling(Some(&keliling.live), fix(0.0, None), Cause::Segment, later, &rules())
                .unwrap()
                .changed
        );
    }

    #[test]
    fn keliling_positions_are_throttled_and_never_go_back_in_time() {
        // U2-31.
        let start_at = wib("2027-01-04T07:00");
        let live = keliling_session(start_at);
        let report = |north: f64, recorded: Option<Timestamp>, trigger| LocationReport {
            fix: fix(north, Some(10)),
            recorded_at: recorded,
            trigger,
            device: Some("tok-1"),
        };

        let too_soon = report_location(
            Some(&live),
            report(50.0, None, Trigger::GpsBerkala),
            start_at + SignedDuration::from_secs(5),
            &rules(),
        )
        .unwrap();
        assert!(!too_soon.accepted && !too_soon.change.changed);

        let t = start_at + SignedDuration::from_secs(30);
        let ok = report_location(Some(&live), report(50.0, Some(t), Trigger::GpsBerkala), t, &rules()).unwrap();
        assert!(
            ok.accepted && ok.change.events.is_empty(),
            "periodic positions are not events"
        );
        assert_eq!((ok.change.live.position, ok.change.live.location_at), (at(50.0), t));
        assert_eq!(ok.change.live.auto_end_at, t + SignedDuration::from_mins(60));

        let later = t + SignedDuration::from_secs(30);
        let older = report_location(
            Some(&ok.change.live),
            report(60.0, Some(t - SignedDuration::from_secs(1)), Trigger::GpsBerkala),
            later,
            &rules(),
        )
        .unwrap();
        assert!(!older.accepted);

        let future = report_location(
            Some(&live),
            report(60.0, Some(later + SignedDuration::from_mins(5)), Trigger::GpsBerkala),
            later,
            &rules(),
        );
        assert_eq!(future.map(|_| ()), Err(SessionError::RecordedInFuture));
        assert_eq!(SessionError::RecordedInFuture.field(), Some("recorded_at"));

        // Slightly ahead (clock drift under 2 min) is clamped to now.
        let drift = report_location(
            Some(&live),
            report(60.0, Some(later + SignedDuration::from_secs(90)), Trigger::GpsBerkala),
            later,
            &rules(),
        )
        .unwrap();
        assert_eq!(drift.change.live.location_at, later);
    }

    #[test]
    fn saya_di_sini_sekarang_is_not_throttled() {
        let start_at = wib("2027-01-04T07:00");
        let live = keliling_session(start_at);
        let now = start_at + SignedDuration::from_secs(3);
        let manual = LocationReport {
            fix: fix(20.0, None),
            recorded_at: None,
            trigger: Trigger::Manual,
            device: None,
        };
        assert!(report_location(Some(&live), manual, now, &rules()).unwrap().accepted);
    }

    #[test]
    fn geofence_reports_are_ignored_while_keliling() {
        let live = keliling_session(wib("2027-01-04T07:00"));
        let report = LocationReport {
            fix: fix(500.0, None),
            recorded_at: None,
            trigger: Trigger::GeofenceKeluar,
            device: None,
        };
        assert!(
            !report_location(Some(&live), report, wib("2027-01-04T07:30"), &rules())
                .unwrap()
                .accepted
        );
    }

    #[test]
    fn leaving_the_spot_needs_distance_beyond_radius_plus_accuracy() {
        // U2-34: 300 m with accuracy 20 → left; 160 m with accuracy 40 → GPS jump.
        let now = wib("2027-01-04T08:00");
        let live = mangkal_session(now);
        let report = |north, accuracy| LocationReport {
            fix: fix(north, Some(accuracy)),
            recorded_at: None,
            trigger: Trigger::GeofenceKeluar,
            device: None,
        };

        let jump = report_location(Some(&live), report(160.0, 40), now, &rules()).unwrap();
        assert!(!jump.accepted && jump.change.live.left_spot_at.is_none());

        let left = report_location(Some(&live), report(300.0, 20), now, &rules()).unwrap();
        assert!(left.accepted);
        assert_eq!(left.change.live.left_spot_at, Some(now));
        assert_eq!(
            left.change.live.position, live.position,
            "Mangkal keeps the spot position"
        );
        assert_eq!(kinds(&left.change.events), vec!["KELUAR_RADIUS"]);
        assert!(visibility(&left.change.live, now, rules().hide).pending_move_question);

        let again = report_location(
            Some(&left.change.live),
            report(320.0, 20),
            now + SignedDuration::from_mins(1),
            &rules(),
        )
        .unwrap();
        assert_eq!(again.change.live.left_spot_at, Some(now), "the first time is kept");
        assert!(again.change.events.is_empty());
    }

    #[test]
    fn coming_back_clears_the_question() {
        // U2-35, AT2-43.
        let now = wib("2027-01-04T08:00");
        let live = mangkal_session(now);
        let out = LocationReport {
            fix: fix(300.0, Some(10)),
            recorded_at: None,
            trigger: Trigger::AppDibuka,
            device: None,
        };
        let left = report_location(Some(&live), out, now, &rules()).unwrap().change.live;
        let back = LocationReport {
            fix: fix(155.0, Some(10)),
            recorded_at: None,
            trigger: Trigger::GeofenceMasuk,
            device: None,
        };
        let returned = report_location(Some(&left), back, now + SignedDuration::from_mins(2), &rules()).unwrap();
        assert_eq!(returned.change.live.left_spot_at, None);
        assert_eq!(kinds(&returned.change.events), vec!["KEMBALI_RADIUS"]);
    }

    #[test]
    fn visibility_follows_the_hide_parameters() {
        // U2-32 / U2-36.
        let hide = rules().hide;
        let start_at = wib("2027-01-04T07:00");
        let live = keliling_session(start_at);
        assert!(visibility(&live, start_at + SignedDuration::from_secs(599), hide).visible);
        let stale = visibility(&live, start_at + SignedDuration::from_secs(601), hide);
        assert_eq!(
            (stale.visible, stale.hidden_reason),
            (false, Some(HiddenReason::LokasiLama))
        );
        assert!(HiddenReason::LokasiLama.text().contains("Saya di sini sekarang"));

        let mut mangkal = mangkal_session(start_at);
        mangkal.left_spot_at = Some(start_at);
        assert!(visibility(&mangkal, start_at + SignedDuration::from_mins(4), hide).visible);
        let hidden = visibility(&mangkal, start_at + SignedDuration::from_mins(6), hide);
        assert_eq!(hidden.hidden_reason, Some(HiddenReason::BelumJawabPindah));
        assert_eq!(hidden.hidden_reason.map(HiddenReason::code), Some("BELUM_JAWAB_PINDAH"));
    }

    #[test]
    fn answering_mangkal_di_sini_settles_on_a_new_spot() {
        // U2-36: then M3 at the new spot.
        let now = wib("2027-01-04T08:00");
        let mut live = mangkal_session(now);
        live.left_spot_at = Some(now);
        let later = now + SignedDuration::from_mins(6);
        let plan = answer_moved(
            Some(&live),
            MoveAnswer::MangkalDiSini,
            Some(fix(800.0, None)),
            later,
            &rules(),
        )
        .unwrap();
        let AnswerPlan::NeedsSpot(f) = plan else {
            panic!("expected NeedsSpot")
        };
        let new_spot = Candidate {
            id: 99,
            position: f.position,
            is_primary: false,
            schedule: &[],
        };
        let change = to_mangkal(
            Some(&live),
            &new_spot,
            Some(f),
            Cause::Answer,
            SellerTimezone::Wib,
            later,
            &rules(),
        )
        .unwrap();
        assert_eq!(
            (change.live.spot.map(|s| s.id), change.live.left_spot_at),
            (Some(99), None)
        );
        assert_eq!(kinds(&change.events), vec!["JAWAB_PINDAH", "TEMPAT_DIPILIH"]);
        assert!(visibility(&change.live, later, rules().hide).visible);
    }

    #[test]
    fn answering_at_the_same_spot_or_while_resting_still_clears() {
        let now = wib("2027-01-04T08:00");
        let mut live = take_break(Some(&mangkal_session(now)), now).unwrap().live;
        live.left_spot_at = Some(now);
        let spot = Candidate {
            id: 210,
            position: at(0.0),
            is_primary: true,
            schedule: &[],
        };
        let change = to_mangkal(
            Some(&live),
            &spot,
            None,
            Cause::Answer,
            SellerTimezone::Wib,
            now,
            &rules(),
        )
        .unwrap();
        assert_eq!(
            (change.live.left_spot_at, change.live.status),
            (None, SellingStatus::Istirahat)
        );
        assert_eq!(kinds(&change.events), vec!["JAWAB_PINDAH"]);
    }

    #[test]
    fn answering_keliling_or_berhenti() {
        // U2-37.
        let now = wib("2027-01-04T08:00");
        let mut live = mangkal_session(now);
        live.left_spot_at = Some(now);
        let AnswerPlan::Keliling(change) =
            answer_moved(Some(&live), MoveAnswer::Keliling, Some(fix(400.0, None)), now, &rules()).unwrap()
        else {
            panic!("expected Keliling")
        };
        assert_eq!(
            (change.live.mode, change.live.left_spot_at),
            (SellingMode::Keliling, None)
        );
        assert_eq!(kinds(&change.events), vec!["JAWAB_PINDAH", "GANTI_MODE"]);

        let AnswerPlan::Stop(stopped) = answer_moved(Some(&live), MoveAnswer::Berhenti, None, now, &rules()).unwrap()
        else {
            panic!("expected Stop")
        };
        assert_eq!(stopped.end_reason, EndReason::PindahTempatBerhenti);
        assert_eq!(kinds(&stopped.events), vec!["JAWAB_PINDAH", "BERHENTI"]);

        assert_eq!(
            answer_moved(None, MoveAnswer::Keliling, None, now, &rules()),
            Ok(AnswerPlan::Offline)
        );
        assert_eq!(
            answer_moved(Some(&live), MoveAnswer::Keliling, None, now, &rules()),
            Err(SessionError::PositionRequired)
        );
        assert_eq!(MoveAnswer::parse("MANGKAL_DI_SINI"), Some(MoveAnswer::MangkalDiSini));
    }

    #[test]
    fn stopping_remembers_the_mode_and_is_idempotent() {
        // AT2-35, U2-29.
        let now = wib("2027-01-04T08:00");
        let live = mangkal_session(now);
        let s = stop(Some(&live), EndReason::Pedagang, None).unwrap();
        assert_eq!(
            (s.ended_by, s.last_selling_mode),
            (Actor::Pedagang, SellingMode::Mangkal)
        );
        assert_eq!(kinds(&s.events), vec!["BERHENTI"]);
        assert_eq!(s.events[0].spot_id, Some(210));
        assert_eq!(stop(None, EndReason::Pedagang, None), None);

        for (reason, actor, kind) in [
            (EndReason::AdminHentikan, Actor::Admin, "ADMIN_HENTIKAN"),
            (EndReason::AdminNonaktif, Actor::Admin, "ADMIN_HENTIKAN"),
            (EndReason::AkunNonaktif, Actor::Admin, "ADMIN_HENTIKAN"),
            (EndReason::AutoTanpaLokasi, Actor::Sistem, "AUTO_SELESAI"),
        ] {
            let s = stop(Some(&live), reason, None).unwrap();
            assert_eq!(
                (s.ended_by, s.events[0].kind.code(), s.events[0].actor),
                (actor, kind, actor)
            );
            assert_eq!(s.events[0].to, Some(reason.code()));
        }
    }

    #[test]
    fn auto_end_names_its_reason_from_the_basis() {
        // U2-33 / U2-41.
        let start_at = wib("2027-01-04T07:00");
        let live = keliling_session(start_at);
        assert_eq!(auto_end_due(&live, wib("2027-01-04T08:00")), None);
        assert_eq!(
            auto_end_due(&live, wib("2027-01-04T08:01")),
            Some(EndReason::AutoTanpaLokasi)
        );
        let mangkal = mangkal_session(start_at);
        assert_eq!(
            auto_end_due(&mangkal, wib("2027-01-05T00:00")),
            Some(EndReason::AutoMangkalMaks)
        );
        assert_eq!(AutoEndBasis::Schedule.end_reason(), EndReason::AutoJadwalSelesai);
        assert_eq!(AutoEndBasis::parse("JADWAL"), Some(AutoEndBasis::Schedule));
        assert_eq!(EndReason::AutoJadwalSelesai.push_kind(), Some("SESI_DIAKHIRI_OTOMATIS"));
        assert_eq!(EndReason::AdminHentikan.push_kind(), Some("SESI_DIHENTIKAN_ADMIN"));
        assert_eq!(EndReason::Pedagang.push_kind(), None);
    }

    #[test]
    fn the_reminder_comes_once_in_the_last_ten_minutes() {
        // U2-33: 50 minutes without a position.
        let start_at = wib("2027-01-04T07:00");
        let mut live = keliling_session(start_at);
        assert!(!reminder_due(&live, wib("2027-01-04T07:49")));
        assert!(reminder_due(&live, wib("2027-01-04T07:50")));
        live.reminded_at = Some(wib("2027-01-04T07:50"));
        assert!(!reminder_due(&live, wib("2027-01-04T07:55")));

        // A new position moves `auto_end_at` and re-arms the reminder.
        let t = wib("2027-01-04T07:56");
        let report = LocationReport {
            fix: fix(10.0, None),
            recorded_at: Some(t),
            trigger: Trigger::GpsBerkala,
            device: None,
        };
        let moved = report_location(Some(&live), report, t, &rules()).unwrap().change.live;
        assert_eq!(moved.reminded_at, None);
        assert!(!reminder_due(&live, wib("2027-01-04T08:01")), "never after the end");

        let (title, body) = reminder_text(&live, None, SellerTimezone::Wib);
        assert_eq!(
            (title, body.as_str()),
            (
                "Masih berjualan?",
                "Lokasi Anda belum terkirim. Sesi berakhir pukul 08.00."
            )
        );
        let mangkal = mangkal_session(start_at);
        assert_eq!(
            reminder_text(&mangkal, Some("Depan SDN 3"), SellerTimezone::Wita).1,
            "Sesi di Depan SDN 3 berakhir pukul 20.00."
        );
    }

    #[test]
    fn delivery_now_needs_delivery_enabled() {
        let now = wib("2027-01-04T07:00");
        let live = keliling_session(now);
        let off = set_delivery_now(Some(&live), true, false, now).unwrap();
        assert!(off.changed && !off.live.delivery_available_now);
        assert_eq!((off.events[0].from, off.events[0].to), (Some("true"), Some("false")));
        assert!(!set_delivery_now(Some(&live), true, true, now).unwrap().changed);
        let error = set_delivery_now(Some(&off.live), false, true, now).unwrap_err();
        assert_eq!((error.status(), error.field()), (422, Some("available")));
        assert!(delivery_toggle_visible(&live, true));
        assert!(!delivery_toggle_visible(
            &take_break(Some(&live), now).unwrap().live,
            true
        ));
        assert!(!delivery_toggle_visible(&live, false));
    }

    #[test]
    fn positions_are_checked_against_the_service_area() {
        assert!(Fix::parse(-6.9, 107.6, Some(12)).is_ok());
        assert_eq!(Fix::parse(-12.0, 107.6, None), Err(SessionError::OutOfArea));
        assert_eq!(Fix::parse(-6.9, 150.0, None), Err(SessionError::OutOfArea));
        assert_eq!(Fix::parse(f64::NAN, 107.6, None), Err(SessionError::OutOfArea));
        assert_eq!(Fix::parse(-6.9, 107.6, Some(-1)), Err(SessionError::AccuracyInvalid));
        assert_eq!(
            Fix::parse(-6.9, 107.6, Some(10_001)),
            Err(SessionError::AccuracyInvalid)
        );
        assert_eq!(Fix::parse_optional(None, None, None), Ok(None));
        assert_eq!(
            Fix::parse_optional(Some(-6.9), None, None),
            Err(SessionError::PositionRequired)
        );
        assert_eq!(SessionError::OutOfArea.message(), "Lokasi di luar jangkauan layanan.");
    }

    #[test]
    fn status_texts_for_the_seller() {
        let now = wib("2027-01-04T07:00");
        let live = mangkal_session(now);
        assert_eq!(status_text(&live, Some("Depan SDN 3")), "Sedang mangkal di Depan SDN 3");
        assert_eq!(status_text(&keliling_session(now), None), "Sedang keliling");
        assert_eq!(
            status_text(&take_break(Some(&live), now).unwrap().live, None),
            "Sedang istirahat"
        );
    }

    #[test]
    fn another_phone_is_noticed_for_two_minutes() {
        // AT2-62.
        let now = wib("2027-01-04T07:00");
        let mut live = keliling_session(now);
        live.last_device = Some("tok-2".into());
        assert!(other_device_active(&live, "tok-1", now + SignedDuration::from_secs(60)));
        assert!(!other_device_active(&live, "tok-2", now));
        assert!(!other_device_active(
            &live,
            "tok-1",
            now + SignedDuration::from_secs(121)
        ));
    }

    #[test]
    fn last_end_notices_are_for_system_and_admin_stops_within_12_hours() {
        let ended = wib("2027-01-04T08:00");
        assert!(
            last_end_notice(
                EndReason::AutoTanpaLokasi,
                ended,
                ended + SignedDuration::from_hours(12)
            )
            .is_some()
        );
        assert_eq!(
            last_end_notice(
                EndReason::AutoTanpaLokasi,
                ended,
                ended + SignedDuration::from_hours(13)
            ),
            None
        );
        assert_eq!(last_end_notice(EndReason::Pedagang, ended, ended), None);
        assert_eq!(last_end_notice(EndReason::PindahTempatBerhenti, ended, ended), None);
        for reason in EndReason::ALL {
            assert_eq!(EndReason::parse(reason.code()), Some(reason));
        }
    }

    #[test]
    fn events_expire_after_90_days() {
        let created = ts("2026-10-01T00:00:00Z");
        assert!(!event_expired(created, ts("2026-12-30T00:00:00Z")));
        assert!(event_expired(created, ts("2026-12-30T00:00:01Z")));
        assert_eq!(Trigger::parse("APP_DIBUKA"), Some(Trigger::AppDibuka));
        assert_eq!(Trigger::parse("x"), None);
    }
}
