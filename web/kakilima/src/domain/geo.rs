//! Distance and radius search without PostGIS (§5.1, U90b): a bounding box narrows candidates
//! through the `(lat, lng)` index, then haversine gives the exact distance.
//!
//! ```text
//! WHERE lat BETWEEN :min_lat AND :max_lat AND lng BETWEEN :min_lng AND :max_lng
//! ```
//! followed by [`distance_m`] (or the same formula in SQL) and `distance <= radius`.

/// Mean Earth radius (IUGG), metres.
pub const EARTH_RADIUS_M: f64 = 6_371_008.8;

/// A WGS84 position, as stored in `numeric(10,7)` columns.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coordinate {
    lat: f64,
    lng: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CoordinateError {
    #[error("latitude must be between -90 and 90")]
    Latitude,
    #[error("longitude must be between -180 and 180")]
    Longitude,
}

impl Coordinate {
    pub fn new(lat: f64, lng: f64) -> Result<Self, CoordinateError> {
        if !lat.is_finite() || !(-90.0..=90.0).contains(&lat) {
            return Err(CoordinateError::Latitude);
        }
        if !lng.is_finite() || !(-180.0..=180.0).contains(&lng) {
            return Err(CoordinateError::Longitude);
        }

        Ok(Self { lat, lng })
    }

    pub fn lat(self) -> f64 {
        self.lat
    }

    pub fn lng(self) -> f64 {
        self.lng
    }

    /// Rounded to the 7 decimals of `numeric(10,7)` (about 1 cm).
    pub fn rounded(self) -> Self {
        let round = |value: f64| (value * 1e7).round() / 1e7;
        Self {
            lat: round(self.lat),
            lng: round(self.lng),
        }
    }
}

/// Great-circle distance in metres.
pub fn distance_m(a: Coordinate, b: Coordinate) -> f64 {
    let (lat1, lat2) = (a.lat.to_radians(), b.lat.to_radians());
    let d_lat = lat2 - lat1;
    let d_lng = (b.lng - a.lng).to_radians();

    let h = (d_lat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (d_lng / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_M * h.sqrt().min(1.0).asin()
}

/// An index-friendly rectangle that contains every point within the radius.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundingBox {
    pub min_lat: f64,
    pub max_lat: f64,
    pub min_lng: f64,
    pub max_lng: f64,
}

impl BoundingBox {
    /// Box around `center` for `radius_m`. Near the poles or across the antimeridian it widens to
    /// every longitude rather than splitting in two (never the case inside Indonesia).
    pub fn around(center: Coordinate, radius_m: f64) -> Self {
        let radius_m = radius_m.max(0.0);
        let angular = radius_m / EARTH_RADIUS_M;
        let lat = center.lat.to_radians();

        let min_lat = lat - angular;
        let max_lat = lat + angular;
        let half_pi = std::f64::consts::FRAC_PI_2;

        let (min_lat, max_lat, min_lng, max_lng) = if min_lat > -half_pi && max_lat < half_pi {
            let d_lng = (angular.sin() / lat.cos()).min(1.0).asin();
            let (min_lng, max_lng) = (center.lng.to_radians() - d_lng, center.lng.to_radians() + d_lng);
            if min_lng < -std::f64::consts::PI || max_lng > std::f64::consts::PI {
                (min_lat, max_lat, -180.0, 180.0)
            } else {
                (min_lat, max_lat, min_lng.to_degrees(), max_lng.to_degrees())
            }
        } else {
            (min_lat.max(-half_pi), max_lat.min(half_pi), -180.0, 180.0)
        };

        Self {
            min_lat: min_lat.to_degrees(),
            max_lat: max_lat.to_degrees(),
            min_lng,
            max_lng,
        }
    }

    pub fn contains(&self, point: Coordinate) -> bool {
        (self.min_lat..=self.max_lat).contains(&point.lat) && (self.min_lng..=self.max_lng).contains(&point.lng)
    }
}

/// Whether `point` lies within `radius_m` of `center` (the second, exact filter).
pub fn within_radius(center: Coordinate, point: Coordinate, radius_m: f64) -> bool {
    distance_m(center, point) <= radius_m
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(lat: f64, lng: f64) -> Coordinate {
        Coordinate::new(lat, lng).unwrap()
    }

    #[test]
    fn coordinates_are_range_checked() {
        assert!(Coordinate::new(-90.0, 180.0).is_ok());
        assert_eq!(Coordinate::new(90.1, 0.0), Err(CoordinateError::Latitude));
        assert_eq!(Coordinate::new(0.0, -180.5), Err(CoordinateError::Longitude));
        assert_eq!(Coordinate::new(f64::NAN, 0.0), Err(CoordinateError::Latitude));
        assert_eq!(Coordinate::new(0.0, f64::INFINITY), Err(CoordinateError::Longitude));
    }

    #[test]
    fn rounding_keeps_seven_decimals() {
        let point = c(-6.889_912_345, 107.593_876_549).rounded();
        assert_eq!(point.lat(), -6.889_912_3);
        assert_eq!(point.lng(), 107.593_876_5);
    }

    #[test]
    fn distance_to_itself_is_zero() {
        assert_eq!(distance_m(c(-6.9, 107.6), c(-6.9, 107.6)), 0.0);
    }

    #[test]
    fn one_degree_of_latitude_is_about_111_km() {
        let d = distance_m(c(0.0, 106.0), c(1.0, 106.0));
        assert!((d - 111_195.08).abs() < 1.0, "{d}");
    }

    #[test]
    fn known_city_distances_match_references() {
        // Jakarta (Monas) to Bandung (Gedung Sate): about 119 km on the sphere (WGS84 ellipsoid: within 0.5%).
        let d = distance_m(c(-6.175_392, 106.827_153), c(-6.902_477, 107.618_782));
        assert!((d - 119_098.0).abs() < 600.0, "{d}");

        // Jakarta to Jayapura, across all three zones: about 3,777 km.
        let d = distance_m(c(-6.2088, 106.8456), c(-2.5337, 140.7181));
        assert!((d - 3_776_700.0).abs() < 19_000.0, "{d}");
    }

    #[test]
    fn distance_is_symmetric() {
        let (a, b) = (c(-8.65, 115.2167), c(-0.0263, 109.3425));
        assert!((distance_m(a, b) - distance_m(b, a)).abs() < 1e-6);
    }

    #[test]
    fn antipodal_points_do_not_produce_nan() {
        let d = distance_m(c(0.0, 0.0), c(0.0, 180.0));
        assert!((d - std::f64::consts::PI * EARTH_RADIUS_M).abs() < 1.0);
    }

    #[test]
    fn the_box_contains_every_point_on_the_radius() {
        let center = c(-6.9, 107.6);
        let radius = 3_000.0;
        let bbox = BoundingBox::around(center, radius);

        for step in 0..360 {
            let bearing = f64::from(step).to_radians();
            let point = destination(center, bearing, radius * 0.999_999);
            assert!(bbox.contains(point), "bearing {step}: {point:?} not in {bbox:?}");
            assert!(within_radius(center, point, radius));
        }
    }

    #[test]
    fn the_box_is_tight_around_the_radius() {
        let center = c(-6.9, 107.6);
        let bbox = BoundingBox::around(center, 3_000.0);
        let north = c(bbox.max_lat, center.lng());
        let east = c(center.lat(), bbox.max_lng);
        assert!((distance_m(center, north) - 3_000.0).abs() < 1.0);
        assert!((distance_m(center, east) - 3_000.0).abs() < 5.0);
    }

    #[test]
    fn corners_of_the_box_are_outside_the_radius() {
        let center = c(-6.9, 107.6);
        let bbox = BoundingBox::around(center, 3_000.0);
        assert!(!within_radius(center, c(bbox.max_lat, bbox.max_lng), 3_000.0));
    }

    #[test]
    fn a_zero_or_negative_radius_is_a_point() {
        let center = c(-6.9, 107.6);
        let bbox = BoundingBox::around(center, -5.0);
        assert_eq!((bbox.min_lat, bbox.max_lat), (center.lat(), center.lat()));
        assert!(bbox.contains(center));
    }

    #[test]
    fn boxes_near_the_poles_and_antimeridian_widen_to_all_longitudes() {
        let polar = BoundingBox::around(c(89.99, 10.0), 5_000.0);
        assert_eq!((polar.min_lng, polar.max_lng), (-180.0, 180.0));
        assert_eq!(polar.max_lat, 90.0);

        let dateline = BoundingBox::around(c(0.0, 179.99), 5_000.0);
        assert_eq!((dateline.min_lng, dateline.max_lng), (-180.0, 180.0));
    }

    #[test]
    fn boundary_of_the_radius_is_inclusive() {
        let center = c(-6.9, 107.6);
        let point = c(-6.89, 107.6);
        let exact = distance_m(center, point);
        assert!(within_radius(center, point, exact));
        assert!(!within_radius(center, point, exact - 0.01));
    }

    #[test]
    fn short_hops_match_meridian_and_parallel_arc_lengths() {
        let center = c(-6.914_744, 107.609_810);
        let step = 0.009_f64;
        let meridian = EARTH_RADIUS_M * step.to_radians();
        let parallel = meridian * center.lat().to_radians().cos();

        let north = distance_m(center, c(center.lat() + step, center.lng()));
        let east = distance_m(center, c(center.lat(), center.lng() + step));
        assert!((north - meridian).abs() < 1e-6, "{north} vs {meridian}");
        assert!((east - parallel).abs() < 0.01, "{east} vs {parallel}");
    }

    /// Point at `distance_m` along `bearing` from `from` (spherical direct problem).
    fn destination(from: Coordinate, bearing: f64, distance: f64) -> Coordinate {
        let angular = distance / EARTH_RADIUS_M;
        let lat1 = from.lat().to_radians();
        let lng1 = from.lng().to_radians();
        let lat2 = (lat1.sin() * angular.cos() + lat1.cos() * angular.sin() * bearing.cos()).asin();
        let lng2 = lng1 + (bearing.sin() * angular.sin() * lat1.cos()).atan2(angular.cos() - lat1.sin() * lat2.sin());
        c(lat2.to_degrees(), lng2.to_degrees())
    }
}
