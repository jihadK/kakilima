//! Buyer browsing rules for E30/E31 (PLAN-03 §3, AT3-01..AT3-17, KP3-01..KP3-12).
//!
//! `presence` is derived for display and is not a status (STATUS_FLOW §3 is unchanged). Tahap A
//! has no live data, so callers pass `None` for [`LiveSnapshot`] and every visible seller is
//! [`Presence::Usual`]; Tahap B only has to load the snapshot from the PLAN-02 session data.

use std::cmp::Ordering;

use jiff::{SignedDuration, Timestamp};

use crate::domain::geo::Coordinate;
use crate::domain::seller::{SellerType, SellingStatus, VerificationStatus};

/// AT3-08: rows per E30 response; one more is fetched to answer `has_more`.
pub const RESULT_LIMIT: u32 = 50;

/// AT3-05: saved spots listed in Detail Lapak.
pub const DETAIL_SPOTS_MAX: usize = 5;

/// AT3-06 / §7.2 E30: smallest radius accepted, in km.
pub const RADIUS_MIN_KM: f64 = 0.5;

/// AT3-09: keyword length after normalizing.
pub const KEYWORD_MIN_CHARS: usize = 2;
pub const KEYWORD_MAX_CHARS: usize = 40;

/// §7.1: the service area (Indonesia's bounding box).
pub const LAT_RANGE: (f64, f64) = (-11.0, 6.0);
pub const LNG_RANGE: (f64, f64) = (95.0, 141.0);

/// AT3-17: buyer positions are rounded to 3 decimals (about 110 m) before anything else.
pub const CENTER_DECIMALS: i32 = 3;

pub const NO_SCHEDULE_LABEL: &str = "Jadwal tidak tetap";
pub const NEW_SELLER_LABEL: &str = "Pedagang baru";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Presence {
    Live,
    Usual,
}

impl Presence {
    pub fn code(self) -> &'static str {
        match self {
            Self::Live => "LIVE",
            Self::Usual => "USUAL",
        }
    }
}

/// `selling_mode` of a running session (STATUS_FLOW §3.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SellingMode {
    Keliling,
    Mangkal,
}

impl SellingMode {
    pub fn code(self) -> &'static str {
        match self {
            Self::Keliling => "KELILING",
            Self::Mangkal => "MANGKAL",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Keliling => "Keliling",
            Self::Mangkal => "Mangkal",
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        match code {
            "KELILING" => Some(Self::Keliling),
            "MANGKAL" => Some(Self::Mangkal),
            _ => None,
        }
    }
}

/// AT3-01: who may appear in E30–E33 at all.
pub fn is_listed(verification: VerificationStatus, profile_deleted: bool, account_deactivated: bool) -> bool {
    verification == VerificationStatus::Terverifikasi && !profile_deleted && !account_deactivated
}

/// What PLAN-02 records for a running session (C3-01). Not loaded in Tahap A.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiveSnapshot {
    pub mode: SellingMode,
    pub position: Coordinate,
    pub location_at: Timestamp,
    pub left_spot_at: Option<Timestamp>,
}

/// `lokasi.sembunyi_menit` and `lokasi.pindah_sembunyi_menit`, read per request (AT3-02).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HideRules {
    pub stale_after_minutes: i64,
    pub left_spot_after_minutes: i64,
}

/// AT3-02: whether a seller shows as `LIVE`. A hidden seller (BR-LOK-02/08) is treated as not
/// selling (AT3-03, KP3-02) and may still show as `USUAL`.
pub fn is_live(status: SellingStatus, live: Option<&LiveSnapshot>, rules: HideRules, now: Timestamp) -> bool {
    if status == SellingStatus::Offline {
        return false;
    }
    let Some(live) = live else {
        return false;
    };
    let within = |at: Timestamp, minutes: i64| now.duration_since(at) <= SignedDuration::from_mins(minutes);
    match live.mode {
        SellingMode::Keliling => within(live.location_at, rules.stale_after_minutes),
        SellingMode::Mangkal => live
            .left_spot_at
            .is_none_or(|left| within(left, rules.left_spot_after_minutes)),
    }
}

/// The selling status a buyer sees: anything that is not `LIVE` reads as not selling (AT3-03).
pub fn shown_status(status: SellingStatus, presence: Option<Presence>) -> SellingStatus {
    if presence == Some(Presence::Live) {
        status
    } else {
        SellingStatus::Offline
    }
}

/// E31 `status_text`.
pub fn status_text(status: SellingStatus, mode: Option<SellingMode>, spot_name: Option<&str>) -> String {
    match (status, mode) {
        (SellingStatus::Istirahat, _) => "Istirahat · belum menerima pesanan".to_owned(),
        (SellingStatus::Berjualan, Some(SellingMode::Keliling)) => "Sedang keliling".to_owned(),
        (SellingStatus::Berjualan, Some(SellingMode::Mangkal)) => match spot_name {
            Some(name) => format!("Sedang mangkal di {name}"),
            None => "Sedang mangkal".to_owned(),
        },
        _ => "Tidak sedang berjualan".to_owned(),
    }
}

/// E30 `mode` filter (AT3-11, KP3-03).
pub fn mode_matches_live(filter: SellingMode, mode: SellingMode) -> bool {
    filter == mode
}

pub fn mode_matches_usual(filter: SellingMode, seller_type: SellerType) -> bool {
    matches!(
        (filter, seller_type),
        (_, SellerType::Keduanya)
            | (SellingMode::Keliling, SellerType::Keliling)
            | (SellingMode::Mangkal, SellerType::Mangkal)
    )
}

/// The seller types an E30 `mode` filter accepts for `USUAL` rows.
pub fn usual_types_for(filter: Option<SellingMode>) -> Vec<&'static str> {
    SellerType::ALL
        .into_iter()
        .filter(|kind| filter.is_none_or(|mode| mode_matches_usual(mode, *kind)))
        .map(SellerType::code)
        .collect()
}

/// Inputs of AT3-10 ("Bisa diantar", KP3-05).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeliveryOffer {
    pub enabled: bool,
    pub available_now: bool,
    /// `delivery_radius_km`, or `pesanan.radius_antar_default_km` when empty.
    pub radius_km: f64,
}

/// AT3-10: only a `LIVE` seller who is BERJUALAN (not resting) with "Bisa antar sekarang" on,
/// within the delivery radius of the (rounded) centre. `distance_m` `None` = no buyer position.
pub fn can_deliver(
    presence: Option<Presence>,
    status: SellingStatus,
    offer: DeliveryOffer,
    distance_m: Option<f64>,
) -> Option<bool> {
    let distance_m = distance_m?;
    Some(delivers_now(presence, status, offer) && distance_m <= offer.radius_km * 1000.0)
}

/// E31 `delivery.available_now`.
pub fn delivers_now(presence: Option<Presence>, status: SellingStatus, offer: DeliveryOffer) -> bool {
    presence == Some(Presence::Live) && status == SellingStatus::Berjualan && offer.enabled && offer.available_now
}

/// E31 `delivery.label`: only while `LIVE`.
pub fn delivery_label(
    presence: Option<Presence>,
    status: SellingStatus,
    offer: DeliveryOffer,
    fee: i64,
) -> Option<String> {
    if presence != Some(Presence::Live) {
        return None;
    }
    if delivers_now(presence, status, offer) {
        Some(format!("Bisa diantar · Ongkir {}", rupiah(fee)))
    } else {
        Some("Hanya ambil sendiri".to_owned())
    }
}

/// `Rp5.000`
pub fn rupiah(amount: i64) -> String {
    let digits = amount.unsigned_abs().to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(c);
    }
    let sign = if amount < 0 { "-" } else { "" };
    format!("{sign}Rp{grouped}")
}

/// AT3-17 `distance_label`: "< 100 m", "± 150 m" (50 m steps), "1,2 km".
pub fn distance_label(distance_m: f64) -> String {
    let distance_m = distance_m.max(0.0);
    if distance_m < 100.0 {
        return "< 100 m".to_owned();
    }
    let stepped = (distance_m / 50.0).round() * 50.0;
    if stepped < 1000.0 {
        return format!("± {stepped:.0} m");
    }
    let tenths = (distance_m / 100.0).round() as i64;
    format!("{},{} km", tenths / 10, tenths % 10)
}

/// AT3-14 before PLAN-04: every seller is new.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Completion {
    pub is_new: bool,
    pub percent: Option<u8>,
    pub orders: Option<u32>,
    pub label: String,
}

impl Completion {
    pub fn new_seller() -> Self {
        Self {
            is_new: true,
            percent: None,
            orders: None,
            label: NEW_SELLER_LABEL.to_owned(),
        }
    }
}

/// AT3-23: the spot's free-text area name, else the official area's name, else its address.
pub fn area_label(custom: Option<&str>, official: Option<&str>, address: Option<&str>) -> Option<String> {
    [custom, official, address]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|text| !text.is_empty())
        .map(str::to_owned)
}

/// One input problem of E30/E31, with the message the app shows (`errors.<field>`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum BrowseInputError {
    #[error("location is missing")]
    LocationMissing,
    #[error("location is not a number")]
    LocationInvalid,
    #[error("location is outside Indonesia")]
    LocationOutOfArea,
    #[error("radius is not a number")]
    RadiusInvalid,
    #[error("radius is too small")]
    RadiusTooSmall,
    #[error("keyword is too short")]
    KeywordTooShort,
    #[error("keyword is too long")]
    KeywordTooLong,
    #[error("category is not a valid id")]
    CategoryInvalid,
    #[error("mode is unknown")]
    ModeInvalid,
    #[error("delivery is not a boolean")]
    DeliveryInvalid,
}

impl BrowseInputError {
    pub fn message(self) -> &'static str {
        match self {
            Self::LocationMissing => "Lokasi wajib diisi.",
            Self::LocationInvalid => "Lokasi tidak valid.",
            Self::LocationOutOfArea => "Lokasi di luar jangkauan layanan.",
            Self::RadiusInvalid => "Radius tidak valid.",
            Self::RadiusTooSmall => "Radius minimal 0,5 km.",
            Self::KeywordTooShort => "Ketik minimal 2 huruf.",
            Self::KeywordTooLong => "Kata kunci maksimal 40 huruf.",
            Self::CategoryInvalid => "Kategori tidak ditemukan.",
            Self::ModeInvalid => "Pilih Keliling atau Mangkal.",
            Self::DeliveryInvalid => "Pilihan antar tidak valid.",
        }
    }
}

fn parse_number(text: &str) -> Option<f64> {
    let text = text.trim();
    let valid = !text.is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'-' | b'+' | b'.'));
    valid
        .then(|| text.parse::<f64>().ok())
        .flatten()
        .filter(|value| value.is_finite())
}

/// One coordinate from the query string, checked against the service area.
pub fn parse_axis(text: Option<&str>, range: (f64, f64)) -> Result<f64, BrowseInputError> {
    let text = text.ok_or(BrowseInputError::LocationMissing)?;
    if text.trim().is_empty() {
        return Err(BrowseInputError::LocationMissing);
    }
    let value = parse_number(text).ok_or(BrowseInputError::LocationInvalid)?;
    if !(range.0..=range.1).contains(&value) {
        return Err(BrowseInputError::LocationOutOfArea);
    }
    Ok(value)
}

/// AT3-17: the centre every later step uses. The exact buyer position goes no further.
pub fn rounded_center(lat: f64, lng: f64) -> Coordinate {
    let factor = 10f64.powi(CENTER_DECIMALS);
    let round = |value: f64| (value * factor).round() / factor;
    Coordinate::new(round(lat), round(lng)).expect("a value inside the service area stays a valid coordinate")
}

/// AT3-06, KP3-06: missing → default; above the maximum → the maximum (not an error).
pub fn parse_radius(text: Option<&str>, default_km: f64, max_km: f64) -> Result<f64, BrowseInputError> {
    let Some(text) = text.map(str::trim).filter(|text| !text.is_empty()) else {
        return Ok(default_km.min(max_km));
    };
    let value = parse_number(text).ok_or(BrowseInputError::RadiusInvalid)?;
    if value < RADIUS_MIN_KM {
        return Err(BrowseInputError::RadiusTooSmall);
    }
    Ok(value.min(max_km))
}

/// AT3-09: lower case, single spaces, no punctuation at either end. `None` for an absent, empty
/// or blank parameter (the query extractor already drops blank values, so the two agree).
pub fn normalize_keyword(text: Option<&str>) -> Result<Option<String>, BrowseInputError> {
    let Some(text) = text.filter(|text| !text.trim().is_empty()) else {
        return Ok(None);
    };
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    let trimmed = collapsed.trim_matches(|c: char| !c.is_alphanumeric()).to_owned();
    let length = trimmed.chars().filter(|c| !c.is_whitespace()).count();
    if length < KEYWORD_MIN_CHARS {
        return Err(BrowseInputError::KeywordTooShort);
    }
    if trimmed.chars().count() > KEYWORD_MAX_CHARS {
        return Err(BrowseInputError::KeywordTooLong);
    }
    Ok(Some(trimmed))
}

/// `ILIKE` pattern for "contains", with `%`, `_` and `\` matched literally (U3-11).
pub fn contains_pattern(keyword: &str) -> String {
    let mut pattern = String::with_capacity(keyword.len() + 2);
    pattern.push('%');
    for c in keyword.chars() {
        if matches!(c, '%' | '_' | '\\') {
            pattern.push('\\');
        }
        pattern.push(c);
    }
    pattern.push('%');
    pattern
}

pub fn parse_category(text: Option<&str>) -> Result<Option<i64>, BrowseInputError> {
    let Some(text) = text.map(str::trim).filter(|text| !text.is_empty()) else {
        return Ok(None);
    };
    if !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(BrowseInputError::CategoryInvalid);
    }
    text.parse::<i64>()
        .ok()
        .filter(|id| *id > 0)
        .map(Some)
        .ok_or(BrowseInputError::CategoryInvalid)
}

pub fn parse_mode(text: Option<&str>) -> Result<Option<SellingMode>, BrowseInputError> {
    match text.map(str::trim).filter(|text| !text.is_empty()) {
        None => Ok(None),
        Some(text) => SellingMode::parse(&text.to_ascii_uppercase())
            .map(Some)
            .ok_or(BrowseInputError::ModeInvalid),
    }
}

pub fn parse_delivery(text: Option<&str>) -> Result<bool, BrowseInputError> {
    match text.map(str::trim).filter(|text| !text.is_empty()) {
        None => Ok(false),
        Some(text) => match text.to_ascii_lowercase().as_str() {
            "true" | "1" => Ok(true),
            "false" | "0" => Ok(false),
            _ => Err(BrowseInputError::DeliveryInvalid),
        },
    }
}

/// AT3-07: `LIVE` first, then `USUAL`; nearer first; equal distance → business name.
pub fn result_order(a: (Presence, f64, &str), b: (Presence, f64, &str)) -> Ordering {
    a.0.cmp(&b.0)
        .then(a.1.total_cmp(&b.1))
        .then_with(|| a.2.to_lowercase().cmp(&b.2.to_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULES: HideRules = HideRules {
        stale_after_minutes: 10,
        left_spot_after_minutes: 5,
    };

    fn at(text: &str) -> Timestamp {
        text.parse().unwrap()
    }

    fn snapshot(mode: SellingMode, location_at: &str, left_spot_at: Option<&str>) -> LiveSnapshot {
        LiveSnapshot {
            mode,
            position: Coordinate::new(-6.9, 107.6).unwrap(),
            location_at: at(location_at),
            left_spot_at: left_spot_at.map(at),
        }
    }

    #[test]
    fn only_verified_active_sellers_are_listed() {
        assert!(is_listed(VerificationStatus::Terverifikasi, false, false));
        for status in [
            VerificationStatus::MenungguVerifikasi,
            VerificationStatus::Ditolak,
            VerificationStatus::Nonaktif,
        ] {
            assert!(!is_listed(status, false, false), "{status:?}");
        }
        assert!(!is_listed(VerificationStatus::Terverifikasi, true, false));
        assert!(!is_listed(VerificationStatus::Terverifikasi, false, true));
    }

    #[test]
    fn keliling_is_live_until_the_position_is_older_than_the_hide_minutes() {
        let now = at("2026-12-31T09:00:00Z");
        let fresh = snapshot(SellingMode::Keliling, "2026-12-31T08:50:01Z", None);
        let stale = snapshot(SellingMode::Keliling, "2026-12-31T08:49:59Z", None);
        assert!(is_live(SellingStatus::Berjualan, Some(&fresh), RULES, now));
        assert!(is_live(SellingStatus::Istirahat, Some(&fresh), RULES, now));
        assert!(!is_live(SellingStatus::Berjualan, Some(&stale), RULES, now));
        assert!(!is_live(SellingStatus::Offline, Some(&fresh), RULES, now));
    }

    #[test]
    fn mangkal_hides_after_leaving_the_spot_unanswered() {
        let now = at("2026-12-31T09:00:00Z");
        let old_position = "2026-12-31T06:00:00Z";
        let staying = snapshot(SellingMode::Mangkal, old_position, None);
        let left_4 = snapshot(SellingMode::Mangkal, old_position, Some("2026-12-31T08:56:00Z"));
        let left_6 = snapshot(SellingMode::Mangkal, old_position, Some("2026-12-31T08:54:00Z"));
        assert!(is_live(SellingStatus::Berjualan, Some(&staying), RULES, now));
        assert!(is_live(SellingStatus::Berjualan, Some(&left_4), RULES, now));
        assert!(!is_live(SellingStatus::Berjualan, Some(&left_6), RULES, now));
    }

    #[test]
    fn without_live_data_nobody_is_live_and_buyers_see_not_selling() {
        let now = at("2026-12-31T09:00:00Z");
        assert!(!is_live(SellingStatus::Berjualan, None, RULES, now));
        assert_eq!(
            shown_status(SellingStatus::Berjualan, Some(Presence::Usual)),
            SellingStatus::Offline
        );
        assert_eq!(shown_status(SellingStatus::Istirahat, None), SellingStatus::Offline);
        assert_eq!(
            shown_status(SellingStatus::Istirahat, Some(Presence::Live)),
            SellingStatus::Istirahat
        );
    }

    #[test]
    fn status_texts() {
        assert_eq!(
            status_text(
                SellingStatus::Berjualan,
                Some(SellingMode::Mangkal),
                Some("Depan SDN 3")
            ),
            "Sedang mangkal di Depan SDN 3"
        );
        assert_eq!(
            status_text(SellingStatus::Berjualan, Some(SellingMode::Keliling), None),
            "Sedang keliling"
        );
        assert_eq!(
            status_text(SellingStatus::Istirahat, Some(SellingMode::Keliling), None),
            "Istirahat · belum menerima pesanan"
        );
        assert_eq!(
            status_text(SellingStatus::Offline, None, None),
            "Tidak sedang berjualan"
        );
    }

    #[test]
    fn mode_filter_uses_the_seller_type_for_usual_rows() {
        assert!(mode_matches_usual(SellingMode::Mangkal, SellerType::Keduanya));
        assert!(mode_matches_usual(SellingMode::Mangkal, SellerType::Mangkal));
        assert!(!mode_matches_usual(SellingMode::Mangkal, SellerType::Keliling));
        assert!(!mode_matches_live(SellingMode::Mangkal, SellingMode::Keliling));
        assert_eq!(usual_types_for(None), vec!["KELILING", "MANGKAL", "KEDUANYA"]);
        assert_eq!(
            usual_types_for(Some(SellingMode::Keliling)),
            vec!["KELILING", "KEDUANYA"]
        );
    }

    #[test]
    fn delivery_needs_live_selling_switch_on_and_within_radius() {
        let offer = DeliveryOffer {
            enabled: true,
            available_now: true,
            radius_km: 2.0,
        };
        let live = Some(Presence::Live);
        assert_eq!(
            can_deliver(live, SellingStatus::Berjualan, offer, Some(2000.0)),
            Some(true)
        );
        assert_eq!(
            can_deliver(live, SellingStatus::Berjualan, offer, Some(2100.0)),
            Some(false)
        );
        assert_eq!(
            can_deliver(live, SellingStatus::Istirahat, offer, Some(10.0)),
            Some(false)
        );
        assert_eq!(
            can_deliver(Some(Presence::Usual), SellingStatus::Berjualan, offer, Some(10.0)),
            Some(false)
        );
        let off = DeliveryOffer {
            available_now: false,
            ..offer
        };
        assert_eq!(
            can_deliver(live, SellingStatus::Berjualan, off, Some(10.0)),
            Some(false)
        );
        assert_eq!(can_deliver(live, SellingStatus::Berjualan, offer, None), None);

        assert_eq!(
            delivery_label(live, SellingStatus::Berjualan, offer, 5000).as_deref(),
            Some("Bisa diantar · Ongkir Rp5.000")
        );
        assert_eq!(
            delivery_label(live, SellingStatus::Istirahat, offer, 5000).as_deref(),
            Some("Hanya ambil sendiri")
        );
        assert_eq!(
            delivery_label(Some(Presence::Usual), SellingStatus::Offline, offer, 0),
            None
        );
    }

    #[test]
    fn rupiah_groups_thousands() {
        assert_eq!(rupiah(0), "Rp0");
        assert_eq!(rupiah(500), "Rp500");
        assert_eq!(rupiah(5000), "Rp5.000");
        assert_eq!(rupiah(1_250_000), "Rp1.250.000");
    }

    #[test]
    fn distance_labels_follow_at3_17() {
        assert_eq!(distance_label(0.0), "< 100 m");
        assert_eq!(distance_label(99.9), "< 100 m");
        assert_eq!(distance_label(130.0), "± 150 m");
        assert_eq!(distance_label(180.0), "± 200 m");
        assert_eq!(distance_label(420.0), "± 400 m");
        assert_eq!(distance_label(974.0), "± 950 m");
        assert_eq!(distance_label(980.0), "1,0 km");
        assert_eq!(distance_label(1_249.0), "1,2 km");
        assert_eq!(distance_label(5_960.0), "6,0 km");
    }

    #[test]
    fn area_label_prefers_free_text_then_official_then_address() {
        assert_eq!(
            area_label(Some("Kampung Cibogo"), Some("Sukajadi"), Some("Jl. A")).as_deref(),
            Some("Kampung Cibogo")
        );
        assert_eq!(
            area_label(None, Some("Sukajadi"), Some("Jl. A")).as_deref(),
            Some("Sukajadi")
        );
        assert_eq!(area_label(Some("  "), None, Some("Jl. A")).as_deref(), Some("Jl. A"));
        assert_eq!(area_label(None, None, None), None);
    }

    #[test]
    fn coordinates_must_be_inside_indonesia() {
        assert_eq!(parse_axis(Some("-6.8899"), LAT_RANGE), Ok(-6.8899));
        assert_eq!(
            parse_axis(Some("40"), LAT_RANGE),
            Err(BrowseInputError::LocationOutOfArea)
        );
        assert_eq!(
            parse_axis(Some("abc"), LNG_RANGE),
            Err(BrowseInputError::LocationInvalid)
        );
        assert_eq!(
            parse_axis(Some("NaN"), LNG_RANGE),
            Err(BrowseInputError::LocationInvalid)
        );
        assert_eq!(
            parse_axis(Some("inf"), LNG_RANGE),
            Err(BrowseInputError::LocationInvalid)
        );
        assert_eq!(parse_axis(None, LAT_RANGE), Err(BrowseInputError::LocationMissing));
        assert_eq!(parse_axis(Some(" "), LAT_RANGE), Err(BrowseInputError::LocationMissing));
        assert_eq!(parse_axis(Some("141"), LNG_RANGE), Ok(141.0));
    }

    #[test]
    fn the_center_keeps_three_decimals() {
        let center = rounded_center(-6.889_912, 107.593_876);
        assert_eq!(center.lat(), -6.89);
        assert_eq!(center.lng(), 107.594);
        let center = rounded_center(-6.8895, 107.5935);
        assert!((center.lat() - -6.89).abs() < 1e-9 || (center.lat() - -6.889).abs() < 1e-9);
    }

    #[test]
    fn radius_defaults_and_is_capped_silently() {
        assert_eq!(parse_radius(None, 3.0, 6.0), Ok(3.0));
        assert_eq!(parse_radius(Some(""), 3.0, 6.0), Ok(3.0));
        assert_eq!(parse_radius(Some("5"), 3.0, 6.0), Ok(5.0));
        assert_eq!(parse_radius(Some("20"), 3.0, 6.0), Ok(6.0));
        assert_eq!(parse_radius(Some("0.5"), 3.0, 6.0), Ok(0.5));
        assert_eq!(
            parse_radius(Some("0.1"), 3.0, 6.0),
            Err(BrowseInputError::RadiusTooSmall)
        );
        assert_eq!(
            parse_radius(Some("tiga"), 3.0, 6.0),
            Err(BrowseInputError::RadiusInvalid)
        );
    }

    #[test]
    fn keywords_are_tidied_and_length_checked() {
        assert_eq!(normalize_keyword(None), Ok(None));
        assert_eq!(normalize_keyword(Some("")), Ok(None));
        assert_eq!(
            normalize_keyword(Some("  Bakso   URAT! ")),
            Ok(Some("bakso urat".into()))
        );
        assert_eq!(normalize_keyword(Some("\"mie\"")), Ok(Some("mie".into())));
        assert_eq!(normalize_keyword(Some("b")), Err(BrowseInputError::KeywordTooShort));
        assert_eq!(normalize_keyword(Some("   ")), Ok(None));
        assert_eq!(normalize_keyword(Some("%%")), Err(BrowseInputError::KeywordTooShort));
        assert_eq!(normalize_keyword(Some(&"a".repeat(40))), Ok(Some("a".repeat(40))));
        assert_eq!(
            normalize_keyword(Some(&"a".repeat(41))),
            Err(BrowseInputError::KeywordTooLong)
        );
        assert_eq!(normalize_keyword(Some("ba%so")), Ok(Some("ba%so".into())));
    }

    #[test]
    fn like_wildcards_are_escaped() {
        assert_eq!(contains_pattern("bakso"), "%bakso%");
        assert_eq!(contains_pattern("ba%s_o\\"), "%ba\\%s\\_o\\\\%");
    }

    #[test]
    fn filters_parse_strictly() {
        assert_eq!(parse_category(Some("17")), Ok(Some(17)));
        assert_eq!(parse_category(None), Ok(None));
        assert_eq!(parse_category(Some("0")), Err(BrowseInputError::CategoryInvalid));
        assert_eq!(parse_category(Some("1.5")), Err(BrowseInputError::CategoryInvalid));
        assert_eq!(parse_mode(Some("mangkal")), Ok(Some(SellingMode::Mangkal)));
        assert_eq!(parse_mode(Some("KEDUANYA")), Err(BrowseInputError::ModeInvalid));
        assert_eq!(parse_delivery(Some("true")), Ok(true));
        assert_eq!(parse_delivery(None), Ok(false));
        assert_eq!(parse_delivery(Some("ya")), Err(BrowseInputError::DeliveryInvalid));
    }

    #[test]
    fn live_rows_come_first_then_distance_then_name() {
        let mut rows = [
            (Presence::Usual, 100.0, "Bakso B"),
            (Presence::Live, 900.0, "Sate"),
            (Presence::Usual, 100.0, "bakso A"),
            (Presence::Usual, 50.0, "Zebra"),
        ];
        rows.sort_by(|a, b| result_order(*a, *b));
        assert_eq!(rows.map(|row| row.2), ["Sate", "Zebra", "bakso A", "Bakso B"]);
    }

    #[test]
    fn everyone_is_new_until_plan_04() {
        let completion = Completion::new_seller();
        assert!(completion.is_new);
        assert_eq!(completion.label, "Pedagang baru");
    }
}
