//! The two mobile apps, their token scopes (AT-01, T-01-e), token lifetime (K-12, AT-19), and the
//! minimum-version check (426 `PERLU_PEMBARUAN`).
//!
//! Token issuing waits for the official Laravel Rust token feature (KPT-119); these rules are the
//! part of the contract that does not depend on how tokens are stored.

use std::cmp::Ordering;
use std::fmt;

use jiff::{SignedDuration, Timestamp};

/// `X-App-Id` header and the `app` field of E01, E02, E11 (`CUSTOMER` / `MERCHANT`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AppId {
    /// App Pembeli "KAKI LIMA" (`id.kakilima.customer`)
    Customer,
    /// App Pedagang "KAKI LIMA Pedagang" (`id.kakilima.merchant`)
    Merchant,
}

/// Token ability. Endpoints under `/seller/*` require `pedagang`; buyer endpoints of later plans
/// require `pembeli`; a wrong scope is 403 `TIDAK_DIIZINKAN`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Scope {
    Pembeli,
    Pedagang,
}

impl AppId {
    pub fn code(self) -> &'static str {
        match self {
            Self::Customer => "CUSTOMER",
            Self::Merchant => "MERCHANT",
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        match code {
            "CUSTOMER" => Some(Self::Customer),
            "MERCHANT" => Some(Self::Merchant),
            _ => None,
        }
    }

    pub fn scope(self) -> Scope {
        match self {
            Self::Customer => Scope::Pembeli,
            Self::Merchant => Scope::Pedagang,
        }
    }

    /// The app on the other side of the "Jualan di KAKI LIMA" / "Belanja di KAKI LIMA" link (E10).
    pub fn other(self) -> Self {
        match self {
            Self::Customer => Self::Merchant,
            Self::Merchant => Self::Customer,
        }
    }
}

impl Scope {
    pub fn code(self) -> &'static str {
        match self {
            Self::Pembeli => "pembeli",
            Self::Pedagang => "pedagang",
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        match code {
            "pembeli" => Some(Self::Pembeli),
            "pedagang" => Some(Self::Pedagang),
            _ => None,
        }
    }

    pub fn app(self) -> AppId {
        match self {
            Self::Pembeli => AppId::Customer,
            Self::Pedagang => AppId::Merchant,
        }
    }

    /// E11: the `app` of a push token must belong to the token's scope (otherwise 422).
    pub fn allows_device_app(self, app: AppId) -> bool {
        self.app() == app
    }
}

/// Lifetime rules for app tokens. Defaults are K-12 (180 days) and AT-19 (refresh when fewer than
/// 30 days remain); the lifetime is technical configuration (§13.2 D03), not a system parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TokenPolicy {
    pub lifetime_days: u32,
    pub refresh_within_days: u32,
}

impl Default for TokenPolicy {
    fn default() -> Self {
        Self {
            lifetime_days: 180,
            refresh_within_days: 30,
        }
    }
}

impl TokenPolicy {
    pub fn expires_at(&self, issued_at: Timestamp) -> Timestamp {
        issued_at + days(self.lifetime_days)
    }

    pub fn is_expired(&self, expires_at: Timestamp, now: Timestamp) -> bool {
        now >= expires_at
    }

    /// Whether E18 should issue a fresh token (AT-19). Expired tokens are 401 instead.
    pub fn should_refresh(&self, expires_at: Timestamp, now: Timestamp) -> bool {
        !self.is_expired(expires_at, now) && expires_at.duration_since(now) < days(self.refresh_within_days)
    }
}

fn days(count: u32) -> SignedDuration {
    SignedDuration::from_hours(24 * i64::from(count))
}

/// `X-App-Version` / `min_version` in `MAJOR.MINOR.PATCH` form. Build metadata after `+` is
/// ignored; pre-release tags are not accepted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AppVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl AppVersion {
    pub fn parse(input: &str) -> Option<Self> {
        let core = input.trim().split('+').next()?;
        let mut parts = core.split('.');
        let mut next = || -> Option<u32> {
            let part = parts.next()?;
            if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) || (part.len() > 1 && part.starts_with('0'))
            {
                return None;
            }
            part.parse().ok()
        };

        let version = Self {
            major: next()?,
            minor: next()?,
            patch: next()?,
        };
        parts.next().is_none().then_some(version)
    }

    /// 426 `PERLU_PEMBARUAN` when the app is older than the minimum.
    pub fn needs_upgrade(self, minimum: AppVersion) -> bool {
        self < minimum
    }

    /// The 426 check on an `X-App-Version` header (D-21): a missing or unreadable header counts as
    /// older than the minimum. Not applied to E10 and `/health`.
    pub fn header_needs_upgrade(header: Option<&str>, minimum: AppVersion) -> bool {
        header
            .and_then(Self::parse)
            .is_none_or(|version| version.needs_upgrade(minimum))
    }
}

/// The app a request acts for (D-22). With a token, its scope decides and `X-App-Id` is ignored;
/// a body `app` that disagrees is 422 (`errors.app`). Without a token (E01, E02) the body `app`
/// decides.
pub fn request_app(scope: Option<Scope>, body_app: Option<AppId>) -> Result<AppId, AppConflict> {
    match (scope, body_app) {
        (Some(scope), Some(app)) if scope.app() != app => Err(AppConflict::DisagreesWithToken),
        (Some(scope), _) => Ok(scope.app()),
        (None, Some(app)) => Ok(app),
        (None, None) => Err(AppConflict::Missing),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AppConflict {
    #[error("app does not match the token scope")]
    DisagreesWithToken,
    #[error("app is missing")]
    Missing,
}

impl AppConflict {
    /// `errors.app` of the 422 `DATA_TIDAK_VALID` response.
    pub fn message(self) -> &'static str {
        match self {
            Self::DisagreesWithToken => "Aplikasi tidak sesuai dengan akun yang masuk.",
            Self::Missing => "Aplikasi tidak dikenal.",
        }
    }
}

impl Ord for AppVersion {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch).cmp(&(other.major, other.minor, other.patch))
    }
}

impl PartialOrd for AppVersion {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for AppVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(day: i64) -> Timestamp {
        Timestamp::from_second(1_800_000_000 + day * 86_400).unwrap()
    }

    #[test]
    fn apps_and_scopes_map_both_ways() {
        for app in [AppId::Customer, AppId::Merchant] {
            assert_eq!(AppId::parse(app.code()), Some(app));
            assert_eq!(app.scope().app(), app);
            assert_eq!(Scope::parse(app.scope().code()), Some(app.scope()));
        }
        assert_eq!(AppId::Customer.scope().code(), "pembeli");
        assert_eq!(AppId::Merchant.scope().code(), "pedagang");
    }

    #[test]
    fn unknown_app_and_scope_codes_are_rejected() {
        for code in ["", "customer", "ADMIN", "MERCHANT "] {
            assert_eq!(AppId::parse(code), None, "{code:?}");
        }
        assert_eq!(Scope::parse("PEDAGANG"), None);
    }

    #[test]
    fn the_other_app_is_the_counterpart() {
        assert_eq!(AppId::Customer.other(), AppId::Merchant);
        assert_eq!(AppId::Merchant.other(), AppId::Customer);
    }

    #[test]
    fn device_apps_must_match_the_token_scope() {
        assert!(Scope::Pedagang.allows_device_app(AppId::Merchant));
        assert!(!Scope::Pedagang.allows_device_app(AppId::Customer));
        assert!(Scope::Pembeli.allows_device_app(AppId::Customer));
    }

    #[test]
    fn d21_missing_or_unreadable_versions_need_an_upgrade() {
        let minimum = AppVersion::parse("1.2.0").unwrap();
        assert!(!AppVersion::header_needs_upgrade(Some("1.2.0"), minimum));
        assert!(!AppVersion::header_needs_upgrade(Some("1.10.0+45"), minimum));
        assert!(AppVersion::header_needs_upgrade(Some("1.1.9"), minimum));
        assert!(AppVersion::header_needs_upgrade(None, minimum));
        assert!(AppVersion::header_needs_upgrade(Some(""), minimum));
        assert!(AppVersion::header_needs_upgrade(Some("versi-baru"), minimum));
        assert!(AppVersion::header_needs_upgrade(Some("1.2"), minimum));
    }

    #[test]
    fn d22_the_token_scope_decides_the_app() {
        assert_eq!(
            request_app(Some(Scope::Pedagang), None),
            Ok(AppId::Merchant),
            "X-App-Id is not even consulted"
        );
        assert_eq!(
            request_app(Some(Scope::Pembeli), Some(AppId::Customer)),
            Ok(AppId::Customer)
        );
        assert_eq!(
            request_app(Some(Scope::Pembeli), Some(AppId::Merchant)),
            Err(AppConflict::DisagreesWithToken)
        );
        assert_eq!(request_app(None, Some(AppId::Merchant)), Ok(AppId::Merchant));
        assert_eq!(request_app(None, None), Err(AppConflict::Missing));
        assert_eq!(
            AppConflict::DisagreesWithToken.message(),
            "Aplikasi tidak sesuai dengan akun yang masuk."
        );
    }

    #[test]
    fn d27_token_policy_defaults_are_k12() {
        assert_eq!(
            TokenPolicy::default(),
            TokenPolicy {
                lifetime_days: 180,
                refresh_within_days: 30
            }
        );
    }

    #[test]
    fn tokens_last_180_days() {
        let policy = TokenPolicy::default();
        assert_eq!(policy.expires_at(at(0)), at(180));
        assert!(!policy.is_expired(at(180), at(179)));
        assert!(policy.is_expired(at(180), at(180)));
    }

    #[test]
    fn tokens_refresh_only_in_the_last_30_days() {
        let policy = TokenPolicy::default();
        let expires = at(180);
        assert!(!policy.should_refresh(expires, at(149)));
        assert!(!policy.should_refresh(expires, at(150)));
        assert!(policy.should_refresh(expires, at(150) + SignedDuration::from_secs(1)));
        assert!(policy.should_refresh(expires, at(179)));
        assert!(
            !policy.should_refresh(expires, at(180)),
            "expired tokens get 401, not a refresh"
        );
    }

    #[test]
    fn versions_parse_strictly() {
        assert_eq!(
            AppVersion::parse("1.0.0"),
            Some(AppVersion {
                major: 1,
                minor: 0,
                patch: 0
            })
        );
        assert_eq!(
            AppVersion::parse(" 2.10.3+45 "),
            Some(AppVersion {
                major: 2,
                minor: 10,
                patch: 3
            })
        );
        for bad in [
            "",
            "1",
            "1.0",
            "1.0.0.0",
            "1.0.x",
            "v1.0.0",
            "1.0.0-dev",
            "01.0.0",
            "1..0",
            "-1.0.0",
        ] {
            assert_eq!(AppVersion::parse(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn versions_compare_numerically() {
        let v = |s: &str| AppVersion::parse(s).unwrap();
        assert!(v("1.10.0") > v("1.9.9"));
        assert!(v("1.0.0").needs_upgrade(v("1.0.1")));
        assert!(!v("1.0.1").needs_upgrade(v("1.0.1")));
        assert!(!v("2.0.0").needs_upgrade(v("1.9.0")));
        assert_eq!(v("1.2.3").to_string(), "1.2.3");
    }
}
