use laravel::config::Section;
use laravel::config::app::Environment;

use crate::domain::otp_delivery::{self, OtpDriver, OtpEnvironment, TestNumbers};

/// How OTP codes are sent (PLAN-01 §8.2, §13.2 D03; KPT-188). Checked at start-up: `log` and
/// `OTP_TEST_NUMBERS` only run with `APP_ENV=local`, `array` only in the test suite.
#[derive(Debug, Clone, Section)]
pub struct Otp {
    /// `whatsapp` (WhatsApp, SMS as fallback), `sms`, `log` (local only), `array` (tests only).
    #[env("OTP_DRIVER", default = "whatsapp")]
    pub driver: String,
    /// `number:code` pairs with a fixed code, comma separated. Local only (PLAN-01 §10.5).
    #[env("OTP_TEST_NUMBERS", separator = ",")]
    pub test_numbers: Vec<String>,
    /// SMS Retriever hash per app (PLAN-01 §8.2). Empty = no hash (the app asks to type the code).
    #[env("SMS_APP_HASH_CUSTOMER")]
    pub sms_app_hash_customer: Option<String>,
    #[env("SMS_APP_HASH_MERCHANT")]
    pub sms_app_hash_merchant: Option<String>,
    /// E01 per IP per hour (§5.4, technical configuration).
    #[env("RATE_LIMIT_OTP_IP_PER_JAM", default = 20)]
    pub rate_limit_ip_per_jam: u32,
    /// E01 / E02 per IP per minute (§5.4 D-25, the general public limit).
    #[env("RATE_LIMIT_PUBLIK_IP_PER_MENIT", default = 30)]
    pub rate_limit_publik_ip_per_menit: u32,
}

impl Otp {
    pub fn driver(&self) -> OtpDriver {
        OtpDriver::parse(&self.driver).unwrap_or(OtpDriver::Whatsapp)
    }

    /// Test numbers, or none when they are not allowed here (the start-up check refuses that case
    /// anyway; this keeps a misconfigured value from ever being used).
    pub fn test_numbers(&self, environment: &Environment) -> TestNumbers {
        if otp_environment(environment) != OtpEnvironment::Local {
            return TestNumbers::default();
        }
        TestNumbers::parse(&self.test_numbers).unwrap_or_default()
    }

    /// The start-up check (`src/app.rs`, `booted`).
    pub fn check(&self, environment: &Environment) -> Result<(), String> {
        otp_delivery::check_environment(otp_environment(environment), &self.driver, &self.test_numbers)
            .map_err(|problems| format!("Konfigurasi OTP ditolak: {}", problems.join("; ")))
    }
}

pub fn otp_environment(environment: &Environment) -> OtpEnvironment {
    if environment.is_local() {
        OtpEnvironment::Local
    } else if matches!(environment, Environment::Testing) {
        OtpEnvironment::Testing
    } else {
        OtpEnvironment::Server
    }
}
