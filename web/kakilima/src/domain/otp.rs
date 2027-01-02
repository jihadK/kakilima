//! One-time login codes created and checked by the backend itself (AT-03, §5.4, K-01, K-03).
//!
//! Codes are 6 digits from the OS CSPRNG, stored only as HMAC-SHA256 (keyed with `APP_KEY`) over
//! phone + purpose + app + code (D-14), compared in constant time, single use, and expire. Every limit comes from [`OtpPolicy`], which
//! the caller fills from the `otp.*` system parameters (§6.5) — nothing here is hard-coded except
//! the code length, which AT-03 fixes at 6.
//!
//! The caller owns persistence: it stores `code_hash`, invalidates older codes for the number when
//! a new one is issued (AT-03 "kode baru membatalkan kode lama"), increments `attempts` on a wrong
//! code, and keeps the timestamps of successful sends and wrong attempts for the limits below.
//! Never log an [`OtpCode`] (U20, U97); its `Debug` output is redacted.

use std::fmt;

use hmac::{Hmac, KeyInit, Mac};
use jiff::{SignedDuration, Timestamp};
use sha2::Sha256;
use subtle::ConstantTimeEq;

use super::app::AppId;
use super::phone::Phone;
use super::timezone::SellerTimezone;

pub const CODE_LENGTH: usize = 6;
const CODE_SPACE: u32 = 1_000_000;

/// Hex length of a stored hash (`tbs_otp_codes.code_hash char(64)`).
pub const HASH_HEX_LENGTH: usize = 64;

/// Default of the technical setting `OTP_MAKS_SALAH_PER_JAM` (§5.4, D-05/D-10). Deliberately not a
/// system parameter: the brute-force guard must not be loosened from the Admin portal.
pub const MAKS_SALAH_PER_JAM_DEFAULT: u32 = 10;

/// The `otp.*` parameters (§6.5) plus the per-number wrong-code limit from §5.4.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OtpPolicy {
    /// `otp.berlaku_menit`
    pub berlaku_menit: u32,
    /// `otp.jeda_kirim_ulang_detik`
    pub jeda_kirim_ulang_detik: u32,
    /// `otp.maks_kirim_per_jam`
    pub maks_kirim_per_jam: u32,
    /// `otp.maks_kirim_per_hari` (rolling 24 hours)
    pub maks_kirim_per_hari: u32,
    /// `otp.maks_salah_per_kode`
    pub maks_salah_per_kode: u32,
    /// `otp.kunci_menit`
    pub kunci_menit: u32,
    /// Wrong codes per number within one hour before the number is locked (§5.4: 10). Technical
    /// configuration `OTP_MAKS_SALAH_PER_JAM`, not a §6.5 parameter (D-05); 0 disables the lock.
    pub maks_salah_per_jam: u32,
}

impl OtpPolicy {
    pub fn valid_for(&self) -> SignedDuration {
        SignedDuration::from_mins(i64::from(self.berlaku_menit))
    }

    pub fn resend_cooldown(&self) -> SignedDuration {
        SignedDuration::from_secs(i64::from(self.jeda_kirim_ulang_detik))
    }

    pub fn lock_duration(&self) -> SignedDuration {
        SignedDuration::from_mins(i64::from(self.kunci_menit))
    }

    /// `tbs_otp_codes.expires_at` for a code issued at `issued_at`.
    pub fn expires_at(&self, issued_at: Timestamp) -> Timestamp {
        issued_at + self.valid_for()
    }

    /// E01 `data.expires_in` (seconds).
    pub fn expires_in_secs(&self) -> i64 {
        self.valid_for().as_secs()
    }

    /// E01 `data.resend_in` (seconds).
    pub fn resend_in_secs(&self) -> i64 {
        self.resend_cooldown().as_secs()
    }
}

/// `tbs_otp_codes.purpose`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OtpPurpose {
    Login,
    /// Proving a number set by Admin as `pending_phone` (AT-18).
    GantiNomor,
}

impl OtpPurpose {
    pub fn code(self) -> &'static str {
        match self {
            Self::Login => "LOGIN",
            Self::GantiNomor => "GANTI_NOMOR",
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        match code {
            "LOGIN" => Some(Self::Login),
            "GANTI_NOMOR" => Some(Self::GantiNomor),
            _ => None,
        }
    }
}

/// A plain code. Only ever handed to the WhatsApp/SMS sender; never stored or logged.
#[derive(Clone, PartialEq, Eq)]
pub struct OtpCode(String);

impl OtpCode {
    /// A uniformly random 6-digit code from the operating system's CSPRNG.
    pub fn generate() -> Result<Self, getrandom::Error> {
        let mut failure = None;
        let code = Self::generate_with(|| match getrandom::u32() {
            Ok(value) => Some(value),
            Err(error) => {
                failure = Some(error);
                None
            }
        });

        match (code, failure) {
            (Some(code), _) => Ok(code),
            (None, Some(error)) => Err(error),
            (None, None) => unreachable!("generate_with only stops early when the source fails"),
        }
    }

    /// Rejection sampling over `source` so every code in `000000..=999999` is equally likely.
    fn generate_with(mut source: impl FnMut() -> Option<u32>) -> Option<Self> {
        let accept_below = u32::MAX - (u32::MAX % CODE_SPACE);
        loop {
            let value = source()?;
            if value < accept_below {
                return Some(Self(format!("{:0width$}", value % CODE_SPACE, width = CODE_LENGTH)));
            }
        }
    }

    /// The fixed code of an `OTP_TEST_NUMBERS` entry (`APP_ENV=local` only, PLAN-01 §10.5).
    pub fn fixed(code: &str) -> Option<Self> {
        is_well_formed(code).then(|| Self(code.to_owned()))
    }

    /// The digits, for the message sender only.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for OtpCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OtpCode(******)")
    }
}

/// `true` when `code` looks like a code (6 ASCII digits). Malformed codes are still answered with
/// `OTP_SALAH` by [`OtpHasher::verify`]; this is for client-side style checks.
pub fn is_well_formed(code: &str) -> bool {
    code.len() == CODE_LENGTH && code.bytes().all(|b| b.is_ascii_digit())
}

/// Hashes and verifies codes with the application key.
pub struct OtpHasher<'k> {
    key: &'k [u8],
}

/// The parts of a `tbs_otp_codes` row needed to check an attempt.
#[derive(Debug, Clone, Copy)]
pub struct StoredOtp<'a> {
    pub phone: &'a Phone,
    pub purpose: OtpPurpose,
    pub app: AppId,
    pub code_hash: &'a str,
    pub expires_at: Timestamp,
    pub attempts: u32,
    pub consumed_at: Option<Timestamp>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyOutcome {
    /// Mark the code consumed and sign the user in.
    Accepted,
    /// 422 `OTP_SALAH`. Store `attempts + 1` and record a wrong attempt for [`lock_until`].
    /// `remaining == 0` means the code is now burned; the next attempt gets `Expired`.
    Wrong { remaining: u32 },
    /// 410 `OTP_KEDALUWARSA`: expired, already used, or burned by wrong attempts.
    Expired,
}

impl VerifyOutcome {
    pub fn code(self) -> Option<&'static str> {
        match self {
            Self::Accepted => None,
            Self::Wrong { .. } => Some("OTP_SALAH"),
            Self::Expired => Some("OTP_KEDALUWARSA"),
        }
    }

    pub fn status(self) -> u16 {
        match self {
            Self::Accepted => 200,
            Self::Wrong { .. } => 422,
            Self::Expired => 410,
        }
    }

    pub fn message(self) -> Option<String> {
        match self {
            Self::Accepted => None,
            Self::Wrong { remaining: 0 } => Some("Kode salah. Minta kode baru.".to_owned()),
            Self::Wrong { remaining: 1 } => Some("Kode salah. Tinggal 1 kali percobaan lagi.".to_owned()),
            Self::Wrong { remaining } => Some(format!("Kode salah. Sisa {remaining} kali percobaan.")),
            Self::Expired => Some("Kode sudah tidak berlaku. Minta kode baru.".to_owned()),
        }
    }
}

impl<'k> OtpHasher<'k> {
    pub fn new(key: &'k [u8]) -> Self {
        Self { key }
    }

    /// HMAC-SHA256 over the code bound to its number, purpose, and app (D-14), as 64 lowercase hex
    /// characters.
    pub fn hash(&self, phone: &Phone, purpose: OtpPurpose, app: AppId, code: &str) -> String {
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(self.key).expect("HMAC accepts keys of any length");
        for part in ["kakilima-otp-v2", purpose.code(), phone.as_str(), app.code(), code] {
            mac.update(part.as_bytes());
            mac.update(&[0]);
        }

        hex::encode(mac.finalize().into_bytes())
    }

    pub fn verify(
        &self,
        stored: &StoredOtp<'_>,
        code: &str,
        app: AppId,
        now: Timestamp,
        policy: &OtpPolicy,
    ) -> VerifyOutcome {
        if stored.consumed_at.is_some() || stored.attempts >= policy.maks_salah_per_kode || now >= stored.expires_at {
            return VerifyOutcome::Expired;
        }

        // Hashed with the app that is asking, so a code requested in the other app never matches and
        // counts as a wrong code (D-13).
        let computed = self.hash(stored.phone, stored.purpose, app, code);
        let hash_matches: bool = computed.as_bytes().ct_eq(stored.code_hash.as_bytes()).into();

        if hash_matches && app == stored.app {
            VerifyOutcome::Accepted
        } else {
            VerifyOutcome::Wrong {
                remaining: policy.maks_salah_per_kode.saturating_sub(stored.attempts + 1),
            }
        }
    }
}

/// Why E01 refuses to send a new code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendRefusal {
    /// 429 `OTP_TERKUNCI`: too many wrong codes (also blocks E02).
    Locked { until: Timestamp },
    /// 429 `OTP_BATAS_KIRIM`
    DailyLimit { retry_at: Timestamp },
    /// 429 `OTP_BATAS_KIRIM`
    HourlyLimit { retry_at: Timestamp },
    /// 429 `OTP_TUNGGU`
    Cooldown { retry_at: Timestamp },
}

impl SendRefusal {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Locked { .. } => "OTP_TERKUNCI",
            Self::DailyLimit { .. } | Self::HourlyLimit { .. } => "OTP_BATAS_KIRIM",
            Self::Cooldown { .. } => "OTP_TUNGGU",
        }
    }

    pub fn retry_at(&self) -> Timestamp {
        match *self {
            Self::Locked { until } => until,
            Self::DailyLimit { retry_at } | Self::HourlyLimit { retry_at } | Self::Cooldown { retry_at } => retry_at,
        }
    }

    /// Whole seconds to wait, rounded up (`retry_after` and the `Retry-After` header).
    pub fn retry_after_secs(&self, now: Timestamp) -> i64 {
        ceil_secs(self.retry_at().duration_since(now))
    }

    /// `zone` is the phone's zone from `X-Timezone` (`SellerTimezone::from_header_or_default`).
    pub fn message(&self, now: Timestamp, zone: SellerTimezone) -> String {
        let wait = self.retry_after_secs(now);
        match self {
            Self::Locked { .. } => locked_message(wait),
            Self::DailyLimit { retry_at } | Self::HourlyLimit { retry_at } => format!(
                "Terlalu sering minta kode. Coba lagi pukul {} {}.",
                clock_time(*retry_at, zone),
                zone.label()
            ),
            Self::Cooldown { .. } => format!("Tunggu {wait} detik sebelum minta kode lagi."),
        }
    }
}

/// "Terlalu banyak kode salah. Coba lagi dalam {n} menit." for E01 and E02.
pub fn locked_message(wait_secs: i64) -> String {
    format!(
        "Terlalu banyak kode salah. Coba lagi dalam {} menit.",
        ceil_div(wait_secs, 60).max(1)
    )
}

/// Decides whether a new code may be sent.
///
/// `sends` are the times codes were *successfully* sent to this number (a send where WhatsApp and
/// SMS both failed does not start the cooldown, U71c). `wrong_attempts` are the times wrong codes
/// were entered for this number. Both may contain older entries; only the relevant window counts.
pub fn check_send(
    sends: &[Timestamp],
    wrong_attempts: &[Timestamp],
    now: Timestamp,
    policy: &OtpPolicy,
) -> Result<(), SendRefusal> {
    if let Some(until) = lock_until(wrong_attempts, now, policy) {
        return Err(SendRefusal::Locked { until });
    }

    let mut recent: Vec<Timestamp> = sends.iter().copied().map(|t| t.min(now)).collect();
    recent.sort_unstable_by(|a, b| b.cmp(a));

    let day = SignedDuration::from_hours(24);
    if let Some(retry_at) = limit_reached(&recent, now, day, policy.maks_kirim_per_hari) {
        return Err(SendRefusal::DailyLimit { retry_at });
    }

    if let Some(retry_at) = limit_reached(&recent, now, SignedDuration::from_hours(1), policy.maks_kirim_per_jam) {
        return Err(SendRefusal::HourlyLimit { retry_at });
    }

    if let Some(&latest) = recent.first() {
        let retry_at = latest + policy.resend_cooldown();
        if now < retry_at {
            return Err(SendRefusal::Cooldown { retry_at });
        }
    }

    Ok(())
}

/// `newest_first` holds send times sorted newest first. Returns when the count inside the
/// rolling `window` drops below `max` again, or `None` when another send is allowed now.
fn limit_reached(newest_first: &[Timestamp], now: Timestamp, window: SignedDuration, max: u32) -> Option<Timestamp> {
    if max == 0 {
        return Some(now + window);
    }

    let max = max as usize;
    let in_window = newest_first
        .iter()
        .take_while(|&&t| now.duration_since(t) < window)
        .count();

    (in_window >= max).then(|| newest_first[max - 1] + window)
}

/// When the number is locked after `maks_salah_per_jam` wrong codes within one hour, the time the
/// lock ends (`otp.kunci_menit` after the wrong code that reached the limit). `None` = not locked.
pub fn lock_until(wrong_attempts: &[Timestamp], now: Timestamp, policy: &OtpPolicy) -> Option<Timestamp> {
    let limit = policy.maks_salah_per_jam as usize;
    if limit == 0 || wrong_attempts.len() < limit {
        return None;
    }

    let mut times = wrong_attempts.to_vec();
    times.sort_unstable();

    let hour = SignedDuration::from_hours(1);
    times
        .windows(limit)
        .filter(|w| w[limit - 1].duration_since(w[0]) <= hour)
        .map(|w| w[limit - 1] + policy.lock_duration())
        .max()
        .filter(|&until| until > now)
}

fn ceil_secs(duration: SignedDuration) -> i64 {
    if duration <= SignedDuration::ZERO {
        return 0;
    }

    let secs = duration.as_secs();
    if duration.subsec_nanos() > 0 { secs + 1 } else { secs }
}

fn ceil_div(value: i64, by: i64) -> i64 {
    (value + by - 1).div_euclid(by)
}

/// `HH.mm` in `zone`, rounded up to the next whole minute so the quota is open by then (D-15).
fn clock_time(at: Timestamp, zone: SellerTimezone) -> String {
    let secs = at.as_second() + i64::from(at.subsec_nanosecond() > 0);
    let minute = ceil_div(secs, 60) * 60;
    let at = Timestamp::from_second(minute).unwrap_or(at);
    zone.local(at).strftime("%H.%M").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &[u8] = b"base64:test-application-key";

    fn policy() -> OtpPolicy {
        OtpPolicy {
            berlaku_menit: 5,
            jeda_kirim_ulang_detik: 60,
            maks_kirim_per_jam: 5,
            maks_kirim_per_hari: 10,
            maks_salah_per_kode: 5,
            kunci_menit: 30,
            maks_salah_per_jam: 10,
        }
    }

    fn at(secs: i64) -> Timestamp {
        Timestamp::from_second(1_800_000_000 + secs).unwrap()
    }

    fn phone() -> Phone {
        Phone::parse("081234567890").unwrap()
    }

    struct Fixture {
        phone: Phone,
        hash: String,
    }

    impl Fixture {
        fn new(code: &str) -> Self {
            let phone = phone();
            let hash = OtpHasher::new(KEY).hash(&phone, OtpPurpose::Login, AppId::Merchant, code);
            Self { phone, hash }
        }

        fn stored(&self, attempts: u32, consumed_at: Option<Timestamp>) -> StoredOtp<'_> {
            StoredOtp {
                phone: &self.phone,
                purpose: OtpPurpose::Login,
                app: AppId::Merchant,
                code_hash: &self.hash,
                expires_at: policy().expires_at(at(0)),
                attempts,
                consumed_at,
            }
        }
    }

    fn verify(stored: &StoredOtp<'_>, code: &str, app: AppId, now: Timestamp) -> VerifyOutcome {
        OtpHasher::new(KEY).verify(stored, code, app, now, &policy())
    }

    #[test]
    fn generated_codes_are_six_digits() {
        for _ in 0..200 {
            let code = OtpCode::generate().unwrap();
            assert!(is_well_formed(code.expose()), "{}", code.expose());
        }
    }

    #[test]
    fn generated_codes_vary() {
        let codes: std::collections::HashSet<String> = (0..50)
            .map(|_| OtpCode::generate().unwrap().expose().to_owned())
            .collect();
        assert!(
            codes.len() > 40,
            "50 random codes should almost never collide this much"
        );
    }

    #[test]
    fn small_values_are_zero_padded() {
        let mut values = [7_u32].into_iter();
        assert_eq!(OtpCode::generate_with(|| values.next()).unwrap().expose(), "000007");
    }

    #[test]
    fn values_in_the_biased_tail_are_rejected() {
        let accept_below = u32::MAX - (u32::MAX % CODE_SPACE);
        let mut values = [u32::MAX, accept_below, 123_456].into_iter();
        assert_eq!(OtpCode::generate_with(|| values.next()).unwrap().expose(), "123456");

        let mut values = [accept_below - 1].into_iter();
        assert_eq!(
            OtpCode::generate_with(|| values.next()).unwrap().expose(),
            format!("{}", (accept_below - 1) % CODE_SPACE)
        );
    }

    #[test]
    fn a_failing_source_stops_generation() {
        assert!(OtpCode::generate_with(|| None).is_none());
    }

    #[test]
    fn debug_output_never_shows_the_code() {
        let code = OtpCode("482913".to_owned());
        assert_eq!(format!("{code:?}"), "OtpCode(******)");
        assert!(!format!("{code:?}").contains("482913"));
    }

    #[test]
    fn well_formed_codes_are_exactly_six_ascii_digits() {
        assert!(is_well_formed("000000"));
        assert!(!is_well_formed("12345"));
        assert!(!is_well_formed("1234567"));
        assert!(!is_well_formed("12345a"));
        assert!(!is_well_formed("１２３４５６"));
    }

    #[test]
    fn hashes_are_64_hex_chars_and_never_contain_the_code() {
        let hash = OtpHasher::new(KEY).hash(&phone(), OtpPurpose::Login, AppId::Merchant, "482913");
        assert_eq!(hash.len(), HASH_HEX_LENGTH);
        assert!(hash.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
        assert!(!hash.contains("482913"));
    }

    #[test]
    fn hashes_depend_on_key_phone_purpose_app_and_code() {
        let base = OtpHasher::new(KEY).hash(&phone(), OtpPurpose::Login, AppId::Merchant, "482913");
        let other_phone = Phone::parse("081234567891").unwrap();

        assert_eq!(
            base,
            OtpHasher::new(KEY).hash(&phone(), OtpPurpose::Login, AppId::Merchant, "482913")
        );
        assert_ne!(
            base,
            OtpHasher::new(b"other-key").hash(&phone(), OtpPurpose::Login, AppId::Merchant, "482913")
        );
        assert_ne!(
            base,
            OtpHasher::new(KEY).hash(&other_phone, OtpPurpose::Login, AppId::Merchant, "482913")
        );
        assert_ne!(
            base,
            OtpHasher::new(KEY).hash(&phone(), OtpPurpose::GantiNomor, AppId::Merchant, "482913")
        );
        assert_ne!(
            base,
            OtpHasher::new(KEY).hash(&phone(), OtpPurpose::Login, AppId::Merchant, "482914")
        );
        assert_ne!(
            base,
            OtpHasher::new(KEY).hash(&phone(), OtpPurpose::Login, AppId::Customer, "482913"),
            "D-14: the app is part of the hash"
        );
    }

    #[test]
    fn correct_code_within_validity_is_accepted() {
        let fixture = Fixture::new("482913");
        assert_eq!(
            verify(&fixture.stored(0, None), "482913", AppId::Merchant, at(0)),
            VerifyOutcome::Accepted
        );
        assert_eq!(
            verify(&fixture.stored(4, None), "482913", AppId::Merchant, at(299)),
            VerifyOutcome::Accepted
        );
    }

    #[test]
    fn wrong_codes_count_down_remaining_attempts() {
        let fixture = Fixture::new("482913");
        for (attempts, remaining) in [(0, 4), (1, 3), (2, 2), (3, 1), (4, 0)] {
            assert_eq!(
                verify(&fixture.stored(attempts, None), "000000", AppId::Merchant, at(10)),
                VerifyOutcome::Wrong { remaining },
            );
        }
    }

    #[test]
    fn a_burned_code_is_expired_even_when_correct() {
        let fixture = Fixture::new("482913");
        assert_eq!(
            verify(&fixture.stored(5, None), "482913", AppId::Merchant, at(10)),
            VerifyOutcome::Expired
        );
    }

    #[test]
    fn codes_expire_exactly_at_the_validity_limit() {
        let fixture = Fixture::new("482913");
        assert_eq!(
            verify(&fixture.stored(0, None), "482913", AppId::Merchant, at(300)),
            VerifyOutcome::Expired
        );
        assert_eq!(
            verify(&fixture.stored(0, None), "000000", AppId::Merchant, at(301)),
            VerifyOutcome::Expired
        );
    }

    #[test]
    fn used_codes_cannot_be_reused() {
        let fixture = Fixture::new("482913");
        assert_eq!(
            verify(&fixture.stored(0, Some(at(5))), "482913", AppId::Merchant, at(10)),
            VerifyOutcome::Expired
        );
    }

    #[test]
    fn a_code_only_works_for_the_app_that_requested_it() {
        let fixture = Fixture::new("482913");
        assert_eq!(
            verify(&fixture.stored(0, None), "482913", AppId::Customer, at(10)),
            VerifyOutcome::Wrong { remaining: 4 }
        );
    }

    #[test]
    fn malformed_and_different_length_codes_are_wrong() {
        let fixture = Fixture::new("482913");
        for code in ["", "48291", "4829130", "abcdef"] {
            assert_eq!(
                verify(&fixture.stored(0, None), code, AppId::Merchant, at(10)),
                VerifyOutcome::Wrong { remaining: 4 },
                "{code:?}"
            );
        }
    }

    #[test]
    fn a_tampered_stored_hash_never_matches() {
        let mut fixture = Fixture::new("482913");
        fixture.hash.truncate(10);
        assert_eq!(
            verify(&fixture.stored(0, None), "482913", AppId::Merchant, at(10)),
            VerifyOutcome::Wrong { remaining: 4 }
        );
    }

    #[test]
    fn verify_outcomes_map_to_api_errors() {
        assert_eq!(VerifyOutcome::Accepted.code(), None);
        assert_eq!(VerifyOutcome::Wrong { remaining: 2 }.status(), 422);
        assert_eq!(VerifyOutcome::Wrong { remaining: 2 }.code(), Some("OTP_SALAH"));
        assert_eq!(
            VerifyOutcome::Wrong { remaining: 2 }.message().unwrap(),
            "Kode salah. Sisa 2 kali percobaan."
        );
        assert_eq!(
            VerifyOutcome::Wrong { remaining: 1 }.message().unwrap(),
            "Kode salah. Tinggal 1 kali percobaan lagi."
        );
        assert_eq!(
            VerifyOutcome::Wrong { remaining: 0 }.message().unwrap(),
            "Kode salah. Minta kode baru."
        );
        assert_eq!(VerifyOutcome::Expired.status(), 410);
        assert_eq!(VerifyOutcome::Expired.code(), Some("OTP_KEDALUWARSA"));
    }

    #[test]
    fn policy_values_drive_expiry_and_response_fields() {
        let custom = OtpPolicy {
            berlaku_menit: 10,
            jeda_kirim_ulang_detik: 300,
            ..policy()
        };
        assert_eq!(custom.expires_in_secs(), 600);
        assert_eq!(custom.resend_in_secs(), 300);
        assert_eq!(custom.expires_at(at(0)), at(600));
    }

    #[test]
    fn the_first_send_is_allowed() {
        assert_eq!(check_send(&[], &[], at(0), &policy()), Ok(()));
    }

    #[test]
    fn a_second_send_within_the_cooldown_must_wait() {
        let refusal = check_send(&[at(0)], &[], at(20), &policy()).unwrap_err();
        assert_eq!(refusal, SendRefusal::Cooldown { retry_at: at(60) });
        assert_eq!(refusal.code(), "OTP_TUNGGU");
        assert_eq!(refusal.retry_after_secs(at(20)), 40);
        assert_eq!(
            refusal.message(at(20), SellerTimezone::Wib),
            "Tunggu 40 detik sebelum minta kode lagi."
        );

        assert_eq!(check_send(&[at(0)], &[], at(60), &policy()), Ok(()));
    }

    #[test]
    fn the_sixth_send_in_an_hour_is_refused() {
        let sends: Vec<_> = (0..5).map(|i| at(i * 600)).collect();
        let refusal = check_send(&sends, &[], at(3000), &policy()).unwrap_err();
        assert_eq!(refusal, SendRefusal::HourlyLimit { retry_at: at(3600) });
        assert_eq!(refusal.code(), "OTP_BATAS_KIRIM");
        assert_eq!(refusal.retry_after_secs(at(3000)), 600);
        assert_eq!(
            refusal.message(at(3000), SellerTimezone::Wib),
            "Terlalu sering minta kode. Coba lagi pukul 16.00 WIB."
        );
        assert_eq!(
            refusal.message(at(3000), SellerTimezone::Wita),
            "Terlalu sering minta kode. Coba lagi pukul 17.00 WITA."
        );

        assert_eq!(check_send(&sends, &[], at(3600), &policy()), Ok(()));
    }

    #[test]
    fn the_eleventh_send_in_a_day_is_refused() {
        let sends: Vec<_> = (0..10).map(|i| at(i * 7200)).collect();
        let now = at(9 * 7200 + 120);
        let refusal = check_send(&sends, &[], now, &policy()).unwrap_err();
        assert_eq!(refusal, SendRefusal::DailyLimit { retry_at: at(86_400) });
        assert_eq!(
            refusal.message(now, SellerTimezone::Wit),
            "Terlalu sering minta kode. Coba lagi pukul 17.00 WIT."
        );

        assert_eq!(check_send(&sends, &[], at(86_400), &policy()), Ok(()));
    }

    #[test]
    fn lowering_a_limit_below_existing_sends_waits_for_enough_sends_to_age_out() {
        let sends: Vec<_> = (0..5).map(|i| at(i * 60)).collect();
        let strict = OtpPolicy {
            maks_kirim_per_jam: 3,
            ..policy()
        };
        assert_eq!(
            check_send(&sends, &[], at(400), &strict),
            Err(SendRefusal::HourlyLimit {
                retry_at: at(120 + 3600)
            })
        );
    }

    #[test]
    fn sends_older_than_the_window_do_not_count() {
        let sends: Vec<_> = (0..20).map(|i| at(i * 60)).collect();
        assert_eq!(check_send(&sends, &[], at(19 * 60 + 86_400), &policy()), Ok(()));
    }

    #[test]
    fn unordered_and_future_send_times_are_handled() {
        let sends = [at(30), at(0), at(5000)];
        assert_eq!(
            check_send(&sends, &[], at(40), &policy()),
            Err(SendRefusal::Cooldown { retry_at: at(100) })
        );
    }

    #[test]
    fn ten_wrong_codes_within_an_hour_lock_the_number() {
        let wrong: Vec<_> = (0..10).map(|i| at(i * 300)).collect();
        let now = at(2700);
        assert_eq!(lock_until(&wrong, now, &policy()), Some(at(2700 + 1800)));

        let refusal = check_send(&[], &wrong, now, &policy()).unwrap_err();
        assert_eq!(refusal.code(), "OTP_TERKUNCI");
        assert_eq!(
            refusal.message(now, SellerTimezone::Wib),
            "Terlalu banyak kode salah. Coba lagi dalam 30 menit."
        );
        assert_eq!(lock_until(&wrong, at(2700 + 1800), &policy()), None);
    }

    #[test]
    fn wrong_codes_spread_over_more_than_an_hour_do_not_lock() {
        let wrong: Vec<_> = (0..10).map(|i| at(i * 401)).collect();
        assert_eq!(lock_until(&wrong, at(4000), &policy()), None);
    }

    #[test]
    fn nine_wrong_codes_do_not_lock() {
        let wrong: Vec<_> = (0..9).map(|i| at(i * 10)).collect();
        assert_eq!(lock_until(&wrong, at(100), &policy()), None);
    }

    #[test]
    fn the_lock_can_be_disabled() {
        let wrong: Vec<_> = (0..20).map(|i| at(i * 10)).collect();
        assert_eq!(
            lock_until(
                &wrong,
                at(300),
                &OtpPolicy {
                    maks_salah_per_jam: 0,
                    ..policy()
                }
            ),
            None
        );
    }

    #[test]
    fn the_latest_qualifying_window_sets_the_lock_end() {
        let mut wrong: Vec<_> = (0..10).map(|i| at(i * 60)).collect();
        wrong.push(at(1200));
        assert_eq!(lock_until(&wrong, at(1300), &policy()), Some(at(1200 + 1800)));
    }

    #[test]
    fn d15_quota_time_rounds_up_to_the_next_minute() {
        let refusal = SendRefusal::HourlyLimit { retry_at: at(3601) };
        assert_eq!(
            refusal.message(at(3000), SellerTimezone::Wib),
            "Terlalu sering minta kode. Coba lagi pukul 16.01 WIB."
        );
        let exact = SendRefusal::DailyLimit { retry_at: at(3540) };
        assert_eq!(
            exact.message(at(3000), SellerTimezone::Wib),
            "Terlalu sering minta kode. Coba lagi pukul 15.59 WIB."
        );
    }

    #[test]
    fn locked_messages_round_minutes_up() {
        assert_eq!(
            locked_message(61),
            "Terlalu banyak kode salah. Coba lagi dalam 2 menit."
        );
        assert_eq!(locked_message(1), "Terlalu banyak kode salah. Coba lagi dalam 1 menit.");
        assert_eq!(locked_message(0), "Terlalu banyak kode salah. Coba lagi dalam 1 menit.");
    }

    #[test]
    fn purposes_round_trip_through_their_codes() {
        for purpose in [OtpPurpose::Login, OtpPurpose::GantiNomor] {
            assert_eq!(OtpPurpose::parse(purpose.code()), Some(purpose));
        }
        assert_eq!(OtpPurpose::parse("login"), None);
    }
}
