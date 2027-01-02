use laravel::config::Section;

use crate::domain::app::{AppId, AppVersion, MinimumVersions, TokenPolicy};

/// Technical settings of the mobile API (PLAN-01 §5.4, §13.2 D03). Kept out of the W09 system
/// parameters on purpose: changing them needs a deploy, not a click.
#[derive(Debug, Clone, Section)]
pub struct Api {
    /// K-12 / D-27: changing the 180-day default needs the owner's decision.
    #[env("TOKEN_LIFETIME_DAYS", default = 180)]
    pub token_lifetime_days: u32,
    /// AT-19 / D-27: E18 issues a fresh token when fewer days than this remain.
    #[env("TOKEN_REFRESH_WITHIN_DAYS", default = 30)]
    pub token_refresh_within_days: u32,
    /// D-05 / D-10: wrong codes per number per hour before the number is locked for
    /// `otp.kunci_menit`. Not a system parameter, so the brute-force guard cannot be loosened
    /// from the portal.
    #[env("OTP_MAKS_SALAH_PER_JAM", default = 10)]
    pub otp_maks_salah_per_jam: u32,

    /// D-21 / E10 `min_version` per app. Older (or missing/unreadable) `X-App-Version` → 426.
    #[env("APP_MIN_VERSION_CUSTOMER", default = "1.0.0")]
    pub min_version_customer: String,
    #[env("APP_MIN_VERSION_MERCHANT", default = "1.0.0")]
    pub min_version_merchant: String,
    /// E10 `latest_version` per app (the "Ada versi baru" hint; never forces an update).
    #[env("APP_LATEST_VERSION_CUSTOMER", default = "1.0.0")]
    pub latest_version_customer: String,
    #[env("APP_LATEST_VERSION_MERCHANT", default = "1.0.0")]
    pub latest_version_merchant: String,
    /// E10 store link of the buyer app. The merchant app's link is `PLAY_STORE_MERCHANT_URL`
    /// (`Portal`), shared with the W04/W05 WhatsApp message so there is one value.
    #[env(
        "PLAY_STORE_CUSTOMER_URL",
        default = "https://play.google.com/store/apps/details?id=id.kakilima.customer"
    )]
    pub play_store_customer_url: String,

    /// §5.4 / D-26 guest browsing limit (E09, E10, E19): per IP per minute. Raise it if mobile
    /// operators' shared IPs (CGNAT) hit 429 during the trial.
    #[env("RATE_LIMIT_JELAJAH_IP_PER_MENIT", default = 60)]
    pub rate_limit_jelajah_ip_per_menit: u32,
    /// Guest browsing limit per IP per day.
    #[env("RATE_LIMIT_JELAJAH_IP_PER_HARI", default = 2000)]
    pub rate_limit_jelajah_ip_per_hari: u32,
    /// Guest browsing limit per `X-Install-Id` per minute.
    #[env("RATE_LIMIT_JELAJAH_INSTALL_PER_MENIT", default = 30)]
    pub rate_limit_jelajah_install_per_menit: u32,

    /// §5.4 endpoints with a token: requests per token per minute.
    #[env("RATE_LIMIT_TOKEN_PER_MENIT", default = 60)]
    pub rate_limit_token_per_menit: u32,
    /// PLAN-03 D3-02 E33: numbers revealed per account per hour / per day.
    #[env("RATE_LIMIT_KONTAK_PER_JAM", default = 30)]
    pub rate_limit_kontak_per_jam: u32,
    #[env("RATE_LIMIT_KONTAK_PER_HARI", default = 100)]
    pub rate_limit_kontak_per_hari: u32,

    /// PLAN-03 D3-02: E30 rows per response, at most 50 (AT3-08; the spec caps it).
    #[env("SEARCH_MAX_RESULTS", default = 50)]
    pub search_max_results: u32,
    /// E30 server cache per rounded centre + filters (§5.4, DB3-2). `0` turns it off.
    #[env("SEARCH_CACHE_TTL_SECONDS", default = 15)]
    pub search_cache_ttl_seconds: u32,
    /// E30 `meta.refresh_after_s` (AT3-19).
    #[env("SEARCH_REFRESH_SECONDS", default = 15)]
    pub search_refresh_seconds: u32,
}

/// An `APP_MIN_VERSION_*` / `APP_LATEST_VERSION_*` value that is not `MAJOR.MINOR.PATCH`.
#[derive(Debug, thiserror::Error)]
#[error("{variable} is not a MAJOR.MINOR.PATCH version")]
pub struct InvalidVersionConfig {
    variable: &'static str,
}

impl Api {
    pub fn token_policy(&self) -> TokenPolicy {
        TokenPolicy {
            lifetime_days: self.token_lifetime_days,
            refresh_within_days: self.token_refresh_within_days,
        }
    }

    pub fn minimum_versions(&self) -> Result<MinimumVersions, InvalidVersionConfig> {
        Ok(MinimumVersions {
            customer: version(&self.min_version_customer, "APP_MIN_VERSION_CUSTOMER")?,
            merchant: version(&self.min_version_merchant, "APP_MIN_VERSION_MERCHANT")?,
        })
    }

    /// E10 `latest_version`; never lower than the minimum.
    pub fn latest_version(&self, app: AppId) -> Result<AppVersion, InvalidVersionConfig> {
        let latest = match app {
            AppId::Customer => version(&self.latest_version_customer, "APP_LATEST_VERSION_CUSTOMER")?,
            AppId::Merchant => version(&self.latest_version_merchant, "APP_LATEST_VERSION_MERCHANT")?,
        };
        Ok(latest.max(self.minimum_versions()?.of(app)))
    }
}

fn version(value: &str, variable: &'static str) -> Result<AppVersion, InvalidVersionConfig> {
    AppVersion::parse(value).ok_or(InvalidVersionConfig { variable })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::otp::MAKS_SALAH_PER_JAM_DEFAULT;

    #[test]
    fn env_defaults_match_the_domain_defaults() {
        let api = Api::default();
        assert_eq!(api.token_policy(), TokenPolicy::default());
        assert_eq!(api.otp_maks_salah_per_jam, MAKS_SALAH_PER_JAM_DEFAULT);
        let one = AppVersion::parse("1.0.0").unwrap();
        assert_eq!(
            api.minimum_versions().unwrap(),
            MinimumVersions {
                customer: one,
                merchant: one
            }
        );
        assert_eq!(
            (
                api.rate_limit_jelajah_ip_per_menit,
                api.rate_limit_jelajah_install_per_menit,
                api.rate_limit_jelajah_ip_per_hari
            ),
            (60, 30, 2000),
            "D-26"
        );
    }

    #[test]
    fn latest_is_never_below_the_minimum_and_bad_versions_are_reported() {
        let api = Api {
            min_version_merchant: "1.3.0".into(),
            latest_version_merchant: "1.2.0".into(),
            ..Api::default()
        };
        assert_eq!(
            api.latest_version(AppId::Merchant).unwrap(),
            AppVersion::parse("1.3.0").unwrap()
        );

        let broken = Api {
            min_version_customer: "1.0".into(),
            ..Api::default()
        };
        assert_eq!(
            broken.minimum_versions().unwrap_err().to_string(),
            "APP_MIN_VERSION_CUSTOMER is not a MAJOR.MINOR.PATCH version"
        );
    }
}
