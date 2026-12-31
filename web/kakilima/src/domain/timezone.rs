//! Indonesian time zones (K-11, AT-15, BR-WKT, §5.1).
//!
//! Events are stored in UTC. Responses send ISO 8601 with an offset: objects that belong to a
//! stall use the stall's zone (plus `timezone` and `timezone_label`); everything else uses the
//! phone's `X-Timezone`, defaulting to `Asia/Jakarta`. None of the three zones observe DST.

use jiff::civil::DateTime;
use jiff::tz::{Offset, TimeZone};
use jiff::{Timestamp, ZonedDateTime};

/// A stall's zone (`tbm_seller_profiles.timezone`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SellerTimezone {
    #[default]
    Wib,
    Wita,
    Wit,
}

pub const ALL: [SellerTimezone; 3] = [SellerTimezone::Wib, SellerTimezone::Wita, SellerTimezone::Wit];

/// ISO 8601 with a numeric offset, e.g. `2026-11-20T20:00:00+08:00`.
const ISO_WITH_OFFSET: &str = "%Y-%m-%dT%H:%M:%S%:z";

impl SellerTimezone {
    pub fn iana(self) -> &'static str {
        match self {
            Self::Wib => "Asia/Jakarta",
            Self::Wita => "Asia/Makassar",
            Self::Wit => "Asia/Jayapura",
        }
    }

    /// `timezone_label`: WIB / WITA / WIT.
    pub fn label(self) -> &'static str {
        match self {
            Self::Wib => "WIB",
            Self::Wita => "WITA",
            Self::Wit => "WIT",
        }
    }

    pub fn offset_hours(self) -> i8 {
        match self {
            Self::Wib => 7,
            Self::Wita => 8,
            Self::Wit => 9,
        }
    }

    /// E10 `timezones[].offset`: `+07:00`.
    pub fn offset_label(self) -> String {
        format!("+{:02}:00", self.offset_hours())
    }

    pub fn time_zone(self) -> TimeZone {
        TimeZone::get(self.iana()).unwrap_or_else(|_| TimeZone::fixed(Offset::constant(self.offset_hours())))
    }

    pub fn parse(iana: &str) -> Option<Self> {
        ALL.into_iter().find(|zone| zone.iana() == iana)
    }

    /// AT-15 path B: the phone's `X-Timezone` when it is one of the three Indonesian zones,
    /// otherwise `Asia/Jakarta`.
    pub fn from_header_or_default(header: Option<&str>) -> Self {
        header.and_then(|value| Self::parse(value.trim())).unwrap_or_default()
    }

    /// Zone of a Kemendagri region code (`11` … `96`, or a longer code such as `32.73.01.1001`),
    /// by its two-digit province prefix. Used to fill `tbm_areas.timezone` and AT-15 path A.
    pub fn for_region_code(code: &str) -> Option<Self> {
        let province: u8 = code.get(..2)?.parse().ok()?;
        match province {
            // Sumatra, Riau Islands, Java, West & Central Kalimantan
            11..=19 | 21 | 31..=36 | 61 | 62 => Some(Self::Wib),
            // Bali, Nusa Tenggara, South/East/North Kalimantan, Sulawesi
            51..=53 | 63..=65 | 71..=76 => Some(Self::Wita),
            // Maluku, North Maluku, all Papua provinces
            81 | 82 | 91..=96 => Some(Self::Wit),
            _ => None,
        }
    }

    /// The wall-clock time in this zone for a UTC instant.
    pub fn local(self, at: Timestamp) -> ZonedDateTime {
        at.to_zoned_datetime(self.time_zone())
    }

    /// UTC instant of a stall wall-clock time (schedule, hand-over time). Never ambiguous because
    /// these zones have no DST.
    pub fn to_utc(self, local: DateTime) -> Timestamp {
        local
            .to_zoned_datetime(self.time_zone())
            .map(|zoned| zoned.timestamp())
            .expect("fixed-offset Indonesian zones map every local time to one instant")
    }

    pub fn format(self, at: Timestamp) -> String {
        self.local(at).strftime(ISO_WITH_OFFSET).to_string()
    }
}

/// PLAN-02 AT2-33: the nearest kecamatan with coordinates counts only within this distance.
pub const AUTO_ZONE_MAX_DISTANCE_M: f64 = 50_000.0;

/// AT2-33, on every Mulai Jualan: the stall's new zone, or `None` to keep the stored one. A zone
/// corrected by Admin is never overwritten; no area within 50 km keeps the zone as it is.
/// `nearest` is the zone of the nearest area with coordinates and its distance in metres.
pub fn zone_on_start(
    current: SellerTimezone,
    set_by_admin: bool,
    nearest: Option<(SellerTimezone, f64)>,
) -> Option<SellerTimezone> {
    if set_by_admin {
        return None;
    }
    nearest
        .filter(|(_, distance)| *distance <= AUTO_ZONE_MAX_DISTANCE_M)
        .map(|(zone, _)| zone)
        .filter(|zone| *zone != current)
}

/// The zone for objects that belong to the user (notifications, profile, `server_time`):
/// any valid IANA zone from `X-Timezone`, otherwise `Asia/Jakarta`.
pub fn display_zone(header: Option<&str>) -> TimeZone {
    header
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .and_then(|value| TimeZone::get(value).ok())
        .unwrap_or_else(|| SellerTimezone::Wib.time_zone())
}

/// ISO 8601 with offset in `zone`.
pub fn format_in(at: Timestamp, zone: &TimeZone) -> String {
    at.to_zoned_datetime(zone.clone()).strftime(ISO_WITH_OFFSET).to_string()
}

/// Accepts an ISO 8601 instant with any offset (`Z`, `+07:00`, …) and returns it in UTC.
/// Input without an offset is rejected, since it cannot be placed on the timeline.
pub fn parse_instant(input: &str) -> Option<Timestamp> {
    input.trim().parse::<Timestamp>().ok()
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;

    fn utc(input: &str) -> Timestamp {
        input.parse().unwrap()
    }

    #[test]
    fn zones_have_iana_names_labels_and_offsets() {
        assert_eq!(SellerTimezone::Wib.iana(), "Asia/Jakarta");
        assert_eq!(SellerTimezone::Wita.label(), "WITA");
        assert_eq!(SellerTimezone::Wit.offset_label(), "+09:00");
        assert_eq!(SellerTimezone::default(), SellerTimezone::Wib);
        for zone in ALL {
            assert_eq!(SellerTimezone::parse(zone.iana()), Some(zone));
        }
    }

    #[test]
    fn registration_header_falls_back_to_jakarta() {
        assert_eq!(
            SellerTimezone::from_header_or_default(Some("Asia/Jayapura")),
            SellerTimezone::Wit
        );
        assert_eq!(
            SellerTimezone::from_header_or_default(Some(" Asia/Makassar ")),
            SellerTimezone::Wita
        );
        assert_eq!(
            SellerTimezone::from_header_or_default(Some("Europe/London")),
            SellerTimezone::Wib
        );
        assert_eq!(
            SellerTimezone::from_header_or_default(Some("asia/makassar")),
            SellerTimezone::Wib
        );
        assert_eq!(
            SellerTimezone::from_header_or_default(Some("Asia/Pontianak")),
            SellerTimezone::Wib
        );
        assert_eq!(SellerTimezone::from_header_or_default(None), SellerTimezone::Wib);
    }

    #[test]
    fn region_codes_map_to_provincial_zones() {
        assert_eq!(SellerTimezone::for_region_code("12"), Some(SellerTimezone::Wib)); // Sumatera Utara (Medan)
        assert_eq!(
            SellerTimezone::for_region_code("32.73.01.1001"),
            Some(SellerTimezone::Wib)
        ); // Bandung
        assert_eq!(SellerTimezone::for_region_code("35"), Some(SellerTimezone::Wib)); // Jawa Timur (Banyuwangi)
        assert_eq!(SellerTimezone::for_region_code("51"), Some(SellerTimezone::Wita)); // Bali (Gilimanuk, Denpasar)
        assert_eq!(SellerTimezone::for_region_code("62"), Some(SellerTimezone::Wib)); // Kalimantan Tengah
        assert_eq!(SellerTimezone::for_region_code("63"), Some(SellerTimezone::Wita)); // Kalimantan Selatan
        assert_eq!(SellerTimezone::for_region_code("73"), Some(SellerTimezone::Wita)); // Sulawesi Selatan
        assert_eq!(SellerTimezone::for_region_code("91"), Some(SellerTimezone::Wit)); // Papua (Jayapura)
        assert_eq!(SellerTimezone::for_region_code("96"), Some(SellerTimezone::Wit)); // Papua Barat Daya
    }

    #[test]
    fn unknown_region_codes_are_rejected() {
        for code in ["", "3", "00", "20", "37", "54", "97", "xx"] {
            assert_eq!(SellerTimezone::for_region_code(code), None, "{code:?}");
        }
    }

    #[test]
    fn utc_instants_format_with_the_stall_offset() {
        let at = utc("2026-11-20T12:00:00Z");
        assert_eq!(SellerTimezone::Wib.format(at), "2026-11-20T19:00:00+07:00");
        assert_eq!(SellerTimezone::Wita.format(at), "2026-11-20T20:00:00+08:00");
        assert_eq!(SellerTimezone::Wit.format(at), "2026-11-20T21:00:00+09:00");
    }

    #[test]
    fn formatting_crosses_midnight_into_the_local_date() {
        assert_eq!(
            SellerTimezone::Wit.format(utc("2026-12-31T16:30:00Z")),
            "2027-01-01T01:30:00+09:00"
        );
    }

    #[test]
    fn stall_wall_clock_times_convert_to_utc() {
        let local = date(2026, 11, 20).at(20, 0, 0, 0);
        assert_eq!(SellerTimezone::Wita.to_utc(local), utc("2026-11-20T12:00:00Z"));
        assert_eq!(
            SellerTimezone::Wib.to_utc(date(2026, 1, 1).at(6, 0, 0, 0)),
            utc("2025-12-31T23:00:00Z")
        );
    }

    #[test]
    fn wall_clock_round_trips() {
        for zone in ALL {
            let local = date(2027, 3, 15).at(6, 30, 0, 0);
            assert_eq!(zone.local(zone.to_utc(local)).datetime(), local);
        }
    }

    #[test]
    fn user_objects_use_any_valid_header_zone() {
        let at = utc("2026-11-17T02:30:00Z");
        assert_eq!(
            format_in(at, &display_zone(Some("Asia/Makassar"))),
            "2026-11-17T10:30:00+08:00"
        );
        assert_eq!(
            format_in(at, &display_zone(Some("Europe/London"))),
            "2026-11-17T02:30:00+00:00"
        );
        assert_eq!(
            format_in(at, &display_zone(Some("Not/AZone"))),
            "2026-11-17T09:30:00+07:00"
        );
        assert_eq!(format_in(at, &display_zone(Some(""))), "2026-11-17T09:30:00+07:00");
        assert_eq!(format_in(at, &display_zone(None)), "2026-11-17T09:30:00+07:00");
    }

    #[test]
    fn the_first_position_updates_an_automatic_zone() {
        use SellerTimezone::{Wib, Wita};
        // U2-30: OTOMATIS WIB starting in Makassar → WITA; ADMIN WIB stays WIB.
        assert_eq!(zone_on_start(Wib, false, Some((Wita, 3_000.0))), Some(Wita));
        assert_eq!(zone_on_start(Wib, true, Some((Wita, 3_000.0))), None);
        assert_eq!(zone_on_start(Wita, false, Some((Wita, 10.0))), None);
        assert_eq!(zone_on_start(Wib, false, Some((Wita, 50_000.0))), Some(Wita));
        assert_eq!(zone_on_start(Wib, false, Some((Wita, 50_001.0))), None);
        assert_eq!(zone_on_start(Wib, false, None), None);
    }

    #[test]
    fn instants_with_any_offset_are_accepted() {
        let expected = utc("2026-11-20T12:00:00Z");
        assert_eq!(parse_instant("2026-11-20T20:00:00+08:00"), Some(expected));
        assert_eq!(parse_instant("2026-11-20T19:00:00+07:00"), Some(expected));
        assert_eq!(parse_instant("2026-11-20T12:00:00Z"), Some(expected));
        assert_eq!(parse_instant("2026-11-20T20:00:00"), None);
        assert_eq!(parse_instant("kemarin"), None);
    }
}
