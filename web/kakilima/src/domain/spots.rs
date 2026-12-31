//! Saved selling spots (PLAN-02 AT2-10..AT2-16, KPT-139, KPT-148): no near-duplicates, at most
//! ten active per stall with automatic removal of a stale one, automatic names, the primary spot,
//! and which spot a session picks (AT2-32).

use jiff::Timestamp;

use crate::domain::geo::{Coordinate, distance_m};
use crate::domain::name::{self, Bounds, NameError};
use crate::domain::schedule::{self, Entry};
use crate::domain::timezone::SellerTimezone;

/// AT2-12: default of `SPOTS_MAX_ACTIVE`.
pub const MAX_ACTIVE: usize = 10;

/// `tbm_seller_spots.name varchar(60)`.
pub const NAME: Bounds = Bounds { min: 2, max: 60 };

/// `tbm_seller_spots.landmark varchar(120)`.
pub const LANDMARK_MAX_CHARS: usize = 120;

/// Spot address (designer spec: 160; the PLAN-01 column is `varchar(255)`).
pub const ADDRESS_MAX_CHARS: usize = 160;

/// A saved spot as the rules need it.
#[derive(Debug, Clone, PartialEq)]
pub struct Spot {
    pub id: i64,
    pub position: Coordinate,
    pub is_primary: bool,
    pub has_schedule: bool,
    /// The spot of the running Mangkal session (AT2-16).
    pub in_use: bool,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

/// Who is saving a new spot. Only the seller's GPS paths (H25, "Mangkal di sini?", E25) remove a
/// stale spot automatically and reuse a nearby one; Admin (W14) chooses the point on purpose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Creator {
    SellerGps,
    Admin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewSpotPlan {
    /// AT2-11: a saved spot lies within the Mangkal radius; use it instead.
    Reuse { id: i64 },
    Create {
        /// KPT-139: soft-delete this spot first, in the same transaction.
        remove: Option<i64>,
        /// The stall's first spot becomes primary.
        primary: bool,
        /// Admin: a saved spot within the radius (W14 shows a warning and may still save).
        near_existing: Option<i64>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SpotError {
    /// 422 `BATAS_TERCAPAI`
    #[error("spot limit reached")]
    LimitReached,
    /// 409 `TEMPAT_SEDANG_DIPAKAI`
    #[error("spot is in use")]
    InUse,
    /// 422 `errors.name`
    #[error("invalid name")]
    Name(NameError),
    /// 422 `errors.landmark`
    #[error("landmark too long")]
    LandmarkTooLong,
    /// 422 `errors.address`
    #[error("address too long")]
    AddressTooLong,
}

impl SpotError {
    pub fn code(self) -> &'static str {
        match self {
            Self::LimitReached => "BATAS_TERCAPAI",
            Self::InUse => "TEMPAT_SEDANG_DIPAKAI",
            Self::Name(_) | Self::LandmarkTooLong | Self::AddressTooLong => "DATA_TIDAK_VALID",
        }
    }

    pub fn status(self) -> u16 {
        match self {
            Self::InUse => 409,
            _ => 422,
        }
    }

    pub fn field(self) -> Option<&'static str> {
        match self {
            Self::Name(_) => Some("name"),
            Self::LandmarkTooLong => Some("landmark"),
            Self::AddressTooLong => Some("address"),
            Self::LimitReached | Self::InUse => None,
        }
    }

    pub fn message(self) -> String {
        match self {
            Self::LimitReached => {
                format!(
                    "Tempat mangkal sudah {MAX_ACTIVE}. Hapus tempat yang tidak dipakai lagi di menu Tempat mangkal saya."
                )
            }
            Self::InUse => "Tempat ini sedang Anda pakai. Ganti tempat dulu.".to_owned(),
            Self::Name(_) => "Nama tempat 2–60 huruf.".to_owned(),
            Self::LandmarkTooLong => format!("Patokan paling banyak {LANDMARK_MAX_CHARS} huruf."),
            Self::AddressTooLong => format!("Alamat paling banyak {ADDRESS_MAX_CHARS} huruf."),
        }
    }
}

/// The nearest saved spot within `radius_m` of `position`.
pub fn nearest_within(spots: &[Spot], position: Coordinate, radius_m: f64) -> Option<(i64, f64)> {
    spots
        .iter()
        .map(|spot| (spot.id, distance_m(spot.position, position)))
        .filter(|(_, distance)| *distance <= radius_m)
        .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
}

/// AT2-11/12/15 for a new spot at `position`. `spots` are the stall's active spots.
pub fn plan_new_spot(
    spots: &[Spot],
    position: Coordinate,
    radius_m: f64,
    max_active: usize,
    creator: Creator,
) -> Result<NewSpotPlan, SpotError> {
    let near = nearest_within(spots, position, radius_m).map(|(id, _)| id);
    if creator == Creator::SellerGps
        && let Some(id) = near
    {
        return Ok(NewSpotPlan::Reuse { id });
    }

    let remove = if spots.len() >= max_active {
        match creator {
            Creator::SellerGps => Some(auto_removal_candidate(spots).ok_or(SpotError::LimitReached)?),
            Creator::Admin => return Err(SpotError::LimitReached),
        }
    } else {
        None
    };

    Ok(NewSpotPlan::Create {
        remove,
        primary: spots.is_empty(),
        near_existing: near.filter(|_| creator == Creator::Admin),
    })
}

/// KPT-139: not primary, no schedule, not in use, and unused the longest (a never-used spot counts
/// from when it was created).
pub fn auto_removal_candidate(spots: &[Spot]) -> Option<i64> {
    spots
        .iter()
        .filter(|spot| !spot.is_primary && !spot.has_schedule && !spot.in_use)
        .min_by_key(|spot| (spot.last_used_at.unwrap_or(spot.created_at), spot.id))
        .map(|spot| spot.id)
}

/// AT2-16: a spot in use by the running Mangkal session cannot be deleted.
pub fn check_delete(spot: &Spot) -> Result<(), SpotError> {
    if spot.in_use { Err(SpotError::InUse) } else { Ok(()) }
}

/// AT2-15: after deleting the primary spot, the remaining spot used most recently becomes
/// primary (never used → newest).
pub fn next_primary(remaining: &[Spot]) -> Option<i64> {
    remaining
        .iter()
        .max_by_key(|spot| (spot.last_used_at, spot.created_at, spot.id))
        .map(|spot| spot.id)
}

/// AT2-14 / KPT-148: the phone's geocoder name when given, else "Dekat {kelurahan}", else
/// "Tempat jualan {n}" (`n` = active spots + 1).
pub fn spot_name(given: Option<&str>, nearest_area: Option<&str>, active_count: usize) -> Result<String, SpotError> {
    if let Some(given) = given.filter(|text| !text.trim().is_empty()) {
        return name::normalize(given, NAME).map_err(SpotError::Name);
    }
    Ok(fallback_name(nearest_area, active_count))
}

/// E22/E23 `suggestion.name`.
pub fn fallback_name(nearest_area: Option<&str>, active_count: usize) -> String {
    let area = nearest_area
        .map(|text| text.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|text| !text.is_empty());
    match area {
        Some(area) => truncate(&format!("Dekat {area}"), NAME.max),
        None => format!("Tempat jualan {}", active_count + 1),
    }
}

/// Optional landmark: blank → `None`.
pub fn landmark(input: Option<&str>) -> Result<Option<String>, SpotError> {
    optional_text(input, LANDMARK_MAX_CHARS, SpotError::LandmarkTooLong)
}

/// Optional address (from the phone's geocoder or typed): blank → `None`.
pub fn address(input: Option<&str>) -> Result<Option<String>, SpotError> {
    optional_text(input, ADDRESS_MAX_CHARS, SpotError::AddressTooLong)
}

fn optional_text(input: Option<&str>, max: usize, error: SpotError) -> Result<Option<String>, SpotError> {
    let Some(text) = input.map(|t| t.split_whitespace().collect::<Vec<_>>().join(" ")) else {
        return Ok(None);
    };
    if text.is_empty() {
        return Ok(None);
    }
    if text.chars().count() > max {
        return Err(error);
    }
    Ok(Some(text))
}

/// E46 `meta.replace_candidate`: the spot a new GPS spot would replace, only once the stall is full.
pub fn replace_candidate(spots: &[Spot], max_active: usize) -> Option<i64> {
    if spots.len() < max_active {
        return None;
    }
    auto_removal_candidate(spots)
}

fn truncate(text: &str, max: usize) -> String {
    text.chars().take(max).collect::<String>().trim_end().to_owned()
}

/// A spot a session may settle on, with its schedule.
#[derive(Debug, Clone, PartialEq)]
pub struct Candidate<'a> {
    pub id: i64,
    pub position: Coordinate,
    pub is_primary: bool,
    pub schedule: &'a [Entry],
}

/// AT2-32: among saved spots within `radius_m` of `position`, prefer (1) one whose schedule
/// covers now in the stall's zone, (2) the nearest (to the metre), (3) the primary spot.
pub fn pick<'a>(
    candidates: &'a [Candidate<'a>],
    position: Coordinate,
    radius_m: f64,
    now: Timestamp,
    zone: SellerTimezone,
) -> Option<&'a Candidate<'a>> {
    candidates
        .iter()
        .map(|c| (c, distance_m(c.position, position)))
        .filter(|(_, distance)| *distance <= radius_m)
        .min_by_key(|(c, distance)| {
            let covers = schedule::covering(c.schedule, now, zone).is_some();
            (!covers, distance.round() as i64, !c.is_primary, c.id)
        })
        .map(|(c, _)| c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::schedule::{RowInput, parse_rows};

    fn ts(text: &str) -> Timestamp {
        text.parse().unwrap()
    }

    const BASE: (f64, f64) = (-6.9, 107.6);

    /// A point `north_m` metres north of the base.
    fn at(north_m: f64) -> Coordinate {
        Coordinate::new(BASE.0 + north_m / 111_195.0, BASE.1).unwrap()
    }

    fn spot(id: i64, north_m: f64) -> Spot {
        Spot {
            id,
            position: at(north_m),
            is_primary: false,
            has_schedule: false,
            in_use: false,
            last_used_at: None,
            created_at: ts("2026-12-01T00:00:00Z"),
        }
    }

    fn full(count: i64) -> Vec<Spot> {
        (1..=count).map(|id| spot(id, id as f64 * 1_000.0)).collect()
    }

    #[test]
    fn a_saved_spot_within_the_radius_is_reused() {
        // U2-10: 100 m from a saved spot with radius 150.
        let spots = vec![spot(7, 0.0)];
        assert_eq!(
            plan_new_spot(&spots, at(100.0), 150.0, MAX_ACTIVE, Creator::SellerGps),
            Ok(NewSpotPlan::Reuse { id: 7 })
        );
        assert_eq!(
            plan_new_spot(&spots, at(200.0), 150.0, MAX_ACTIVE, Creator::SellerGps),
            Ok(NewSpotPlan::Create {
                remove: None,
                primary: false,
                near_existing: None
            })
        );
    }

    #[test]
    fn the_nearest_of_several_close_spots_is_reused() {
        let spots = vec![spot(1, 0.0), spot(2, 120.0)];
        assert_eq!(nearest_within(&spots, at(100.0), 150.0).map(|(id, _)| id), Some(2));
    }

    #[test]
    fn admin_gets_a_warning_instead_of_reuse() {
        let spots = vec![spot(7, 0.0)];
        assert_eq!(
            plan_new_spot(&spots, at(50.0), 150.0, MAX_ACTIVE, Creator::Admin),
            Ok(NewSpotPlan::Create {
                remove: None,
                primary: false,
                near_existing: Some(7)
            })
        );
    }

    #[test]
    fn the_first_spot_becomes_primary() {
        assert_eq!(
            plan_new_spot(&[], at(0.0), 150.0, MAX_ACTIVE, Creator::SellerGps),
            Ok(NewSpotPlan::Create {
                remove: None,
                primary: true,
                near_existing: None
            })
        );
    }

    #[test]
    fn a_full_stall_drops_the_stalest_unscheduled_spot() {
        // U2-11, KPT-139.
        let mut spots = full(10);
        for s in &mut spots {
            s.last_used_at = Some(ts("2026-12-20T00:00:00Z"));
        }
        spots[0].is_primary = true;
        spots[1].has_schedule = true;
        spots[2].in_use = true;
        spots[3].last_used_at = Some(ts("2026-12-10T00:00:00Z"));
        spots[4].last_used_at = None; // never used, created 2026-12-01: the stalest.
        assert_eq!(
            plan_new_spot(&spots, at(-5_000.0), 150.0, MAX_ACTIVE, Creator::SellerGps),
            Ok(NewSpotPlan::Create {
                remove: Some(5),
                primary: false,
                near_existing: None
            })
        );
    }

    #[test]
    fn a_full_stall_with_nothing_removable_is_refused() {
        let mut spots = full(10);
        for s in &mut spots {
            s.has_schedule = true;
        }
        spots[0].is_primary = true;
        let error = plan_new_spot(&spots, at(-5_000.0), 150.0, MAX_ACTIVE, Creator::SellerGps).unwrap_err();
        assert_eq!(
            (error, error.status(), error.code()),
            (SpotError::LimitReached, 422, "BATAS_TERCAPAI")
        );
        assert!(error.message().contains("sudah 10"));
    }

    #[test]
    fn a_full_stall_still_reuses_a_nearby_spot() {
        let spots = full(10);
        assert_eq!(
            plan_new_spot(&spots, at(1_050.0), 150.0, MAX_ACTIVE, Creator::SellerGps),
            Ok(NewSpotPlan::Reuse { id: 1 })
        );
    }

    #[test]
    fn admin_is_never_given_an_automatic_removal() {
        assert_eq!(
            plan_new_spot(&full(10), at(-5_000.0), 150.0, MAX_ACTIVE, Creator::Admin),
            Err(SpotError::LimitReached)
        );
    }

    #[test]
    fn a_spot_in_use_cannot_be_deleted() {
        // U2-13.
        let mut s = spot(1, 0.0);
        assert_eq!(check_delete(&s), Ok(()));
        s.in_use = true;
        let error = check_delete(&s).unwrap_err();
        assert_eq!((error.status(), error.code()), (409, "TEMPAT_SEDANG_DIPAKAI"));
        assert_eq!(error.message(), "Tempat ini sedang Anda pakai. Ganti tempat dulu.");
    }

    #[test]
    fn the_most_recently_used_spot_becomes_primary() {
        // U2-14.
        let mut a = spot(1, 0.0);
        let mut b = spot(2, 500.0);
        let c = spot(3, 900.0);
        a.last_used_at = Some(ts("2026-12-30T00:00:00Z"));
        b.last_used_at = Some(ts("2026-12-31T00:00:00Z"));
        assert_eq!(next_primary(&[a.clone(), b, c.clone()]), Some(2));
        assert_eq!(next_primary(&[c.clone(), a]), Some(1));
        let mut newer = spot(4, 0.0);
        newer.created_at = ts("2026-12-15T00:00:00Z");
        assert_eq!(next_primary(&[c, newer]), Some(4));
        assert_eq!(next_primary(&[]), None);
    }

    #[test]
    fn names_come_from_the_phone_then_the_area_then_a_number() {
        assert_eq!(
            spot_name(Some("  Jl.  Sukajadi "), Some("Sukajadi"), 2).unwrap(),
            "Jl. Sukajadi"
        );
        assert_eq!(spot_name(Some("  "), Some("Sukajadi"), 2).unwrap(), "Dekat Sukajadi");
        assert_eq!(spot_name(None, None, 2).unwrap(), "Tempat jualan 3");
        assert_eq!(spot_name(None, Some("  "), 0).unwrap(), "Tempat jualan 1");
        assert_eq!(spot_name(Some("A"), None, 0), Err(SpotError::Name(NameError::TooShort)));
        assert_eq!(fallback_name(Some(&"x".repeat(80)), 0).chars().count(), 60);
    }

    #[test]
    fn landmarks_are_optional_and_bounded() {
        assert_eq!(landmark(None), Ok(None));
        assert_eq!(landmark(Some("   ")), Ok(None));
        assert_eq!(landmark(Some(" Sebelah  warung ")), Ok(Some("Sebelah warung".into())));
        assert_eq!(landmark(Some(&"a".repeat(121))), Err(SpotError::LandmarkTooLong));
        assert_eq!(SpotError::LandmarkTooLong.field(), Some("landmark"));
        assert!(landmark(Some(&"a".repeat(120))).is_ok());
    }

    #[test]
    fn addresses_are_optional_and_at_most_160_characters() {
        assert_eq!(
            address(Some("  Jl. Sukajadi  No. 12 ")),
            Ok(Some("Jl. Sukajadi No. 12".into()))
        );
        assert_eq!(address(Some("")), Ok(None));
        assert!(address(Some(&"a".repeat(160))).is_ok());
        let error = address(Some(&"a".repeat(161))).unwrap_err();
        assert_eq!(
            (error, error.field(), error.code()),
            (SpotError::AddressTooLong, Some("address"), "DATA_TIDAK_VALID")
        );
    }

    #[test]
    fn the_replace_candidate_is_shown_only_when_full() {
        let mut spots = full(9);
        assert_eq!(replace_candidate(&spots, MAX_ACTIVE), None);
        spots.push(spot(10, 10_000.0));
        spots[0].is_primary = true;
        assert_eq!(replace_candidate(&spots, MAX_ACTIVE), Some(2));
        for s in &mut spots {
            s.has_schedule = true;
        }
        assert_eq!(replace_candidate(&spots, MAX_ACTIVE), None);
    }

    #[test]
    fn picking_prefers_schedule_then_distance_then_primary() {
        let none: Vec<Entry> = vec![];
        // Every day 00:00–23:59 so it always covers now.
        let always = parse_rows(&[RowInput {
            days: &[1, 2, 3, 4, 5, 6, 7],
            start: "00:00",
            end: "23:59",
        }])
        .unwrap();
        let now = ts("2027-01-04T05:00:00Z");
        let zone = SellerTimezone::Wib;

        let near = Candidate {
            id: 1,
            position: at(20.0),
            is_primary: false,
            schedule: &none,
        };
        let scheduled = Candidate {
            id: 2,
            position: at(120.0),
            is_primary: false,
            schedule: &always,
        };
        let primary_same_distance = Candidate {
            id: 3,
            position: at(-20.0),
            is_primary: true,
            schedule: &none,
        };
        let far = Candidate {
            id: 4,
            position: at(400.0),
            is_primary: true,
            schedule: &always,
        };

        let all = [near.clone(), scheduled, primary_same_distance.clone(), far];
        assert_eq!(pick(&all, at(0.0), 150.0, now, zone).map(|c| c.id), Some(2));

        let unscheduled = [near.clone(), primary_same_distance];
        assert_eq!(pick(&unscheduled, at(0.0), 150.0, now, zone).map(|c| c.id), Some(3));

        let one = [near];
        assert_eq!(pick(&one, at(0.0), 150.0, now, zone).map(|c| c.id), Some(1));
        assert_eq!(pick(&one, at(1_000.0), 150.0, now, zone), None);
    }
}
