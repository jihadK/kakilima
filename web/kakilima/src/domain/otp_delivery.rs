//! How OTP codes leave the server (K-01, KPT-188 / KP4-14) and which drivers each environment may
//! use. Framework independent: the caller passes the environment and the raw settings.
//!
//! - `log`: the code is written to the application log — **only `APP_ENV=local`**.
//! - `array`: codes are kept in memory for feature tests — **only `APP_ENV=testing`**.
//! - `whatsapp`: WhatsApp first, SMS as fallback (K-01). `sms`: SMS only.
//! - `OTP_TEST_NUMBERS`: numbers with a fixed code (PLAN-01 §10.5) — **only `APP_ENV=local`**.
//!
//! Any other combination stops the application from starting ([`check_environment`]), so a
//! production or staging server can never print codes or accept a fixed code.

use std::collections::BTreeMap;

use super::otp;
use super::phone::Phone;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OtpDriver {
    Log,
    Array,
    Whatsapp,
    Sms,
}

impl OtpDriver {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "log" => Some(Self::Log),
            "array" => Some(Self::Array),
            "whatsapp" => Some(Self::Whatsapp),
            "sms" => Some(Self::Sms),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Log => "log",
            Self::Array => "array",
            Self::Whatsapp => "whatsapp",
            Self::Sms => "sms",
        }
    }
}

/// The environment as far as OTP is concerned (`APP_ENV`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OtpEnvironment {
    Local,
    Testing,
    /// production, staging, or anything else.
    Server,
}

/// Numbers with a fixed code, from `OTP_TEST_NUMBERS=081100000001:123456,081100000002:654321`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TestNumbers(BTreeMap<Phone, String>);

impl TestNumbers {
    /// Each entry is `number:code`; the code must be 6 digits. Returns every bad entry.
    pub fn parse(entries: &[String]) -> Result<Self, Vec<String>> {
        let mut numbers = BTreeMap::new();
        let mut problems = Vec::new();
        for entry in entries
            .iter()
            .map(|entry| entry.trim())
            .filter(|entry| !entry.is_empty())
        {
            let parsed = entry
                .split_once(':')
                .and_then(|(number, code)| Some((Phone::parse(number).ok()?, code.trim())))
                .filter(|(_, code)| otp::is_well_formed(code));
            match parsed {
                Some((phone, code)) => {
                    numbers.insert(phone, code.to_owned());
                }
                None => problems.push(format!(
                    "OTP_TEST_NUMBERS: entri ke-{} bukan `nomor:kode 6 digit`",
                    numbers.len() + problems.len() + 1
                )),
            }
        }
        if problems.is_empty() {
            Ok(Self(numbers))
        } else {
            Err(problems)
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn code_for(&self, phone: &Phone) -> Option<&str> {
        self.0.get(phone).map(String::as_str)
    }
}

/// The start-up check. An error lists every reason the server must not start.
pub fn check_environment(
    environment: OtpEnvironment,
    driver: &str,
    test_numbers: &[String],
) -> Result<(), Vec<String>> {
    let mut problems = Vec::new();
    match OtpDriver::parse(driver) {
        None => problems.push(format!(
            "OTP_DRIVER `{}` tidak dikenal (log, array, whatsapp, sms)",
            driver.trim()
        )),
        Some(OtpDriver::Log) if environment != OtpEnvironment::Local => {
            problems.push("OTP_DRIVER=log hanya boleh di APP_ENV=local (kode OTP akan tertulis di log)".to_owned());
        }
        Some(OtpDriver::Array) if environment != OtpEnvironment::Testing => {
            problems.push("OTP_DRIVER=array hanya untuk uji otomatis (APP_ENV=testing)".to_owned());
        }
        Some(_) => {}
    }

    match TestNumbers::parse(test_numbers) {
        Ok(numbers) if !numbers.is_empty() && environment != OtpEnvironment::Local => {
            problems
                .push("OTP_TEST_NUMBERS hanya boleh diisi di APP_ENV=local (nomor uji dengan kode tetap)".to_owned());
        }
        Ok(_) => {}
        Err(errors) => problems.extend(errors),
    }

    if problems.is_empty() { Ok(()) } else { Err(problems) }
}

/// A number safe to write to a log: country code, the first 3 digits, then only the last 3.
/// `+6281234567890` → `+62812*****890`.
pub fn mask_phone(phone: &Phone) -> String {
    let national = phone.national();
    let keep_end = 3.min(national.len());
    let keep_start = 3.min(national.len() - keep_end);
    let hidden = national.len() - keep_start - keep_end;
    format!(
        "+62{}{}{}",
        &national[..keep_start],
        "*".repeat(hidden),
        &national[national.len() - keep_end..]
    )
}

/// The WhatsApp authentication template text (PLAN-01 §8.2).
pub fn whatsapp_text(code: &str) -> String {
    format!("{code} adalah kode masuk KAKI LIMA. Jangan berikan kode ini kepada siapa pun, termasuk Admin.")
}

/// The SMS text in SMS Retriever format, with the app's hash when configured (PLAN-01 §8.2).
pub fn sms_text(code: &str, app_hash: Option<&str>) -> String {
    let text = format!("<#> {code} kode masuk KAKI LIMA. Jangan berikan kepada siapa pun.");
    match app_hash.map(str::trim).filter(|hash| !hash.is_empty()) {
        Some(hash) => format!("{text} {hash}"),
        None => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn the_log_driver_only_runs_locally() {
        assert_eq!(check_environment(OtpEnvironment::Local, "log", &[]), Ok(()));
        for environment in [OtpEnvironment::Testing, OtpEnvironment::Server] {
            assert!(check_environment(environment, "log", &[]).is_err());
            assert!(check_environment(environment, " LOG ", &[]).is_err());
        }
    }

    #[test]
    fn the_array_driver_only_runs_in_tests() {
        assert_eq!(check_environment(OtpEnvironment::Testing, "array", &[]), Ok(()));
        assert!(check_environment(OtpEnvironment::Local, "array", &[]).is_err());
        assert!(check_environment(OtpEnvironment::Server, "array", &[]).is_err());
    }

    #[test]
    fn real_drivers_run_everywhere_and_unknown_ones_nowhere() {
        for environment in [OtpEnvironment::Local, OtpEnvironment::Testing, OtpEnvironment::Server] {
            assert_eq!(check_environment(environment, "whatsapp", &[]), Ok(()));
            assert_eq!(check_environment(environment, "sms", &[]), Ok(()));
            assert!(check_environment(environment, "telegram", &[]).is_err());
        }
    }

    #[test]
    fn test_numbers_are_refused_outside_local() {
        let numbers = entries(&["081100000001:123456"]);
        assert_eq!(check_environment(OtpEnvironment::Local, "log", &numbers), Ok(()));
        let problems = check_environment(OtpEnvironment::Server, "whatsapp", &numbers).unwrap_err();
        assert!(problems[0].contains("OTP_TEST_NUMBERS"));
        assert!(check_environment(OtpEnvironment::Testing, "array", &numbers).is_err());
        assert_eq!(
            check_environment(OtpEnvironment::Server, "whatsapp", &entries(&["", " "])),
            Ok(())
        );
    }

    #[test]
    fn a_server_with_both_mistakes_reports_both() {
        let problems =
            check_environment(OtpEnvironment::Server, "log", &entries(&["081100000001:123456"])).unwrap_err();
        assert_eq!(problems.len(), 2);
    }

    #[test]
    fn test_numbers_parse_into_e164_with_fixed_codes() {
        let numbers = TestNumbers::parse(&entries(&["0811-0000-0001:123456", " +6281100000002 : 000111 "])).unwrap();
        assert_eq!(
            numbers.code_for(&Phone::parse("+6281100000001").unwrap()),
            Some("123456")
        );
        assert_eq!(numbers.code_for(&Phone::parse("081100000002").unwrap()), Some("000111"));
        assert_eq!(numbers.code_for(&Phone::parse("081100000003").unwrap()), None);

        let problems = TestNumbers::parse(&entries(&["081100000001", "081100000001:12345", "abc:123456"])).unwrap_err();
        assert_eq!(problems.len(), 3);
        assert!(
            !problems.iter().any(|problem| problem.contains("12345")),
            "codes are not echoed"
        );
    }

    #[test]
    fn masked_numbers_hide_the_middle() {
        assert_eq!(mask_phone(&Phone::parse("081234567890").unwrap()), "+62812*****890");
        assert_eq!(mask_phone(&Phone::parse("0812345678").unwrap()), "+62812***678");
        let masked = mask_phone(&Phone::parse("081234567890").unwrap());
        assert!(!masked.contains("4567"));
    }

    #[test]
    fn message_texts_follow_plan_01_8_2() {
        assert!(whatsapp_text("482913").starts_with("482913 adalah kode masuk KAKI LIMA."));
        assert_eq!(
            sms_text("482913", Some("FA+9qCX9VSu")),
            "<#> 482913 kode masuk KAKI LIMA. Jangan berikan kepada siapa pun. FA+9qCX9VSu"
        );
        assert_eq!(
            sms_text("482913", Some(" ")),
            "<#> 482913 kode masuk KAKI LIMA. Jangan berikan kepada siapa pun."
        );
    }
}
