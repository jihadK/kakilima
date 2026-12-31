//! Pengaturan Lapak (PLAN-02 AT2-20..AT2-23, KPT-138): delivery, fee, radius, and the contact
//! buttons. Business name, category, and stall type are Admin-only and have no rule here.

pub const FEE_MAX: i64 = 50_000;
pub const RADIUS_MIN_KM: f64 = 0.5;
pub const RADIUS_MAX_KM: f64 = 10.0;

pub const FEE_MESSAGE: &str = "Ongkir Rp0–Rp50.000.";
pub const RADIUS_MESSAGE: &str = "Radius 0,5–10 km, kelipatan 0,5.";
pub const DELIVERY_DISABLED_MESSAGE: &str = "Nyalakan dulu 'Saya bisa mengantar' di Pengaturan Lapak.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SettingsError {
    #[error("delivery fee out of range")]
    Fee,
    #[error("delivery radius out of range or not a multiple of 0.5")]
    Radius,
}

impl SettingsError {
    pub fn field(self) -> &'static str {
        match self {
            Self::Fee => "delivery_fee",
            Self::Radius => "delivery_radius_km",
        }
    }

    pub fn message(self) -> &'static str {
        match self {
            Self::Fee => FEE_MESSAGE,
            Self::Radius => RADIUS_MESSAGE,
        }
    }
}

/// BR-PSN-04: a fixed fee per order, Rp0 allowed.
pub fn check_fee(fee: i64) -> Result<i64, SettingsError> {
    if (0..=FEE_MAX).contains(&fee) {
        Ok(fee)
    } else {
        Err(SettingsError::Fee)
    }
}

/// 0.5–10 km in steps of 0.5; `None` = use `pesanan.radius_antar_default_km`.
pub fn check_radius(radius_km: Option<f64>) -> Result<Option<f64>, SettingsError> {
    let Some(radius) = radius_km else {
        return Ok(None);
    };
    let halves = radius * 2.0;
    let on_step = (halves - halves.round()).abs() < 1e-9;
    if radius.is_finite() && (RADIUS_MIN_KM..=RADIUS_MAX_KM).contains(&radius) && on_step {
        Ok(Some(halves.round() / 2.0))
    } else {
        Err(SettingsError::Radius)
    }
}

/// The radius in force and whether it is the parameter default.
pub fn effective_radius(own_km: Option<f64>, default_km: f64) -> (f64, bool) {
    match own_km {
        Some(radius) => (radius, false),
        None => (default_km, true),
    }
}

/// AT2-20: changing "Saya bisa mengantar" during a session copies the new value to "Bisa antar
/// sekarang"; otherwise the switch keeps its value.
pub fn delivery_now_after_settings(
    session_running: bool,
    old_enabled: bool,
    new_enabled: bool,
    current_now: bool,
) -> bool {
    if session_running && old_enabled != new_enabled {
        new_enabled
    } else {
        current_now && new_enabled
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fee_is_between_zero_and_fifty_thousand() {
        // U2-15.
        assert_eq!(check_fee(0), Ok(0));
        assert_eq!(check_fee(50_000), Ok(50_000));
        assert_eq!(check_fee(60_000), Err(SettingsError::Fee));
        assert_eq!(check_fee(-1), Err(SettingsError::Fee));
        assert_eq!(SettingsError::Fee.message(), "Ongkir Rp0–Rp50.000.");
    }

    #[test]
    fn radius_uses_half_kilometre_steps() {
        // U2-15: 0.3 / 2.5 / null.
        assert_eq!(check_radius(Some(0.3)), Err(SettingsError::Radius));
        assert_eq!(check_radius(Some(2.5)), Ok(Some(2.5)));
        assert_eq!(check_radius(None), Ok(None));
        assert_eq!(check_radius(Some(0.5)), Ok(Some(0.5)));
        assert_eq!(check_radius(Some(10.0)), Ok(Some(10.0)));
        assert_eq!(check_radius(Some(10.5)), Err(SettingsError::Radius));
        assert_eq!(check_radius(Some(1.25)), Err(SettingsError::Radius));
        assert_eq!(check_radius(Some(f64::NAN)), Err(SettingsError::Radius));
        assert_eq!(SettingsError::Radius.field(), "delivery_radius_km");
    }

    #[test]
    fn an_empty_radius_falls_back_to_the_parameter() {
        assert_eq!(effective_radius(None, 2.0), (2.0, true));
        assert_eq!(effective_radius(Some(3.5), 2.0), (3.5, false));
    }

    #[test]
    fn toggling_delivery_during_a_session_copies_to_the_live_switch() {
        // U2-16: switching delivery off mid-session turns "Bisa antar sekarang" off at once.
        assert!(!delivery_now_after_settings(true, true, false, true));
        assert!(delivery_now_after_settings(true, false, true, false));
        // Unchanged delivery keeps the seller's live choice.
        assert!(!delivery_now_after_settings(true, true, true, false));
        assert!(delivery_now_after_settings(true, true, true, true));
        // Outside a session the live switch is reset on the next start anyway.
        assert!(!delivery_now_after_settings(false, true, false, true));
    }
}
