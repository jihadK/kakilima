use laravel::config::Section;

use crate::domain::app::TokenPolicy;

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
}

impl Api {
    pub fn token_policy(&self) -> TokenPolicy {
        TokenPolicy {
            lifetime_days: self.token_lifetime_days,
            refresh_within_days: self.token_refresh_within_days,
        }
    }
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
    }
}
