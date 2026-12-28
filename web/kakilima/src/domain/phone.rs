//! Indonesian mobile numbers (AT-02, BR-AMN-01): every account is keyed by its E.164 number.
//!
//! Accepted input: `0812…`, `62812…`, `+62812…`, `812…`, with spaces, dashes, dots, or
//! parentheses between digits. Only mobile numbers (`+628…`) are accepted in release 1.

use std::fmt;

/// Digits allowed after `+62`. Indonesian mobile numbers are written locally as 10–13 digits
/// including the leading `0` (`0812-345-678` … `0812-3456-78901`), which is 9–12 digits after `+62`.
pub const NATIONAL_DIGITS_MIN: usize = 9;
pub const NATIONAL_DIGITS_MAX: usize = 12;

/// A validated Indonesian mobile number in E.164 form, e.g. `+6281234567890`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Phone(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PhoneError {
    #[error("phone number is empty")]
    Empty,
    #[error("phone number contains characters other than digits and separators")]
    NotANumber,
    #[error("phone number is not an Indonesian mobile number")]
    NotIndonesianMobile,
    #[error("phone number has the wrong number of digits")]
    WrongLength,
}

impl PhoneError {
    /// API error code (E01 422).
    pub const CODE: &'static str = "NOMOR_TIDAK_VALID";

    /// Message shown to the user; the same for every cause so the app has one text to show.
    pub fn message(&self) -> &'static str {
        "Nomor HP tidak valid. Contoh: 0812 3456 7890."
    }
}

impl Phone {
    /// Normalizes user input (or a stored E.164 value) into a validated number.
    pub fn parse(input: &str) -> Result<Self, PhoneError> {
        let input = input.trim();
        if input.is_empty() {
            return Err(PhoneError::Empty);
        }

        let (has_plus, rest) = match input.strip_prefix('+') {
            Some(rest) => (true, rest),
            None => (false, input),
        };

        let mut digits = String::with_capacity(rest.len());
        for c in rest.chars() {
            match c {
                '0'..='9' => digits.push(c),
                ' ' | '-' | '.' | '(' | ')' | '\u{a0}' => {}
                _ => return Err(PhoneError::NotANumber),
            }
        }
        if digits.is_empty() {
            return Err(PhoneError::NotANumber);
        }

        let national = if has_plus {
            digits.strip_prefix("62").ok_or(PhoneError::NotIndonesianMobile)?
        } else if let Some(national) = digits.strip_prefix("62") {
            national
        } else if let Some(national) = digits.strip_prefix('0') {
            national
        } else {
            digits.as_str()
        };

        if !national.starts_with('8') {
            return Err(PhoneError::NotIndonesianMobile);
        }
        if !(NATIONAL_DIGITS_MIN..=NATIONAL_DIGITS_MAX).contains(&national.len()) {
            return Err(PhoneError::WrongLength);
        }

        Ok(Self(format!("+62{national}")))
    }

    /// `+6281234567890`
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Digits after `+62`: `81234567890`.
    pub fn national(&self) -> &str {
        &self.0[3..]
    }

    /// Digits for `https://wa.me/<digits>` (no `+`): `6281234567890`.
    pub fn wa_me_digits(&self) -> &str {
        &self.0[1..]
    }

    /// Local format shown to people (W04 summary, §8.1 `{nomor_hp_lokal}`): `0812-3456-7890`.
    pub fn local_display(&self) -> String {
        let local = format!("0{}", self.national());
        let (head, rest) = local.split_at(4);
        let split = if rest.len() <= 6 { 3 } else { 4 };
        let (middle, tail) = rest.split_at(split);

        format!("{head}-{middle}-{tail}")
    }
}

impl fmt::Display for Phone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for Phone {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e164(input: &str) -> String {
        Phone::parse(input).unwrap().as_str().to_owned()
    }

    #[test]
    fn every_accepted_prefix_normalizes_to_e164() {
        for input in [
            "0812-3456-7890",
            "+6281234567890",
            "6281234567890",
            "81234567890",
            "0812 3456 7890",
        ] {
            assert_eq!(e164(input), "+6281234567890", "{input}");
        }
    }

    #[test]
    fn separators_and_surrounding_whitespace_are_ignored() {
        assert_eq!(e164("  (0812) 3456.7890 "), "+6281234567890");
        assert_eq!(e164("+62 812-3456-7890"), "+6281234567890");
        assert_eq!(e164("0812\u{a0}3456\u{a0}7890"), "+6281234567890");
    }

    #[test]
    fn stored_values_round_trip() {
        let phone = Phone::parse("+6281234567890").unwrap();
        assert_eq!(Phone::parse(phone.as_str()).unwrap(), phone);
    }

    #[test]
    fn landlines_and_foreign_numbers_are_rejected() {
        assert_eq!(Phone::parse("021555123"), Err(PhoneError::NotIndonesianMobile));
        assert_eq!(Phone::parse("+6591234567"), Err(PhoneError::NotIndonesianMobile));
        assert_eq!(Phone::parse("+12025550123"), Err(PhoneError::NotIndonesianMobile));
        assert_eq!(Phone::parse("+62215551234"), Err(PhoneError::NotIndonesianMobile));
        assert_eq!(
            Phone::parse("00 62 812 3456 7890"),
            Err(PhoneError::NotIndonesianMobile)
        );
    }

    #[test]
    fn non_numbers_and_empty_input_are_rejected() {
        assert_eq!(Phone::parse(""), Err(PhoneError::Empty));
        assert_eq!(Phone::parse("   "), Err(PhoneError::Empty));
        assert_eq!(Phone::parse("abc"), Err(PhoneError::NotANumber));
        assert_eq!(Phone::parse("0812-3456-789O"), Err(PhoneError::NotANumber));
        assert_eq!(Phone::parse("+"), Err(PhoneError::NotANumber));
        assert_eq!(Phone::parse("---"), Err(PhoneError::NotANumber));
        assert_eq!(Phone::parse("++6281234567890"), Err(PhoneError::NotANumber));
        assert_eq!(Phone::parse("0812+34567890"), Err(PhoneError::NotANumber));
    }

    #[test]
    fn length_boundaries_follow_10_to_13_local_digits() {
        assert_eq!(Phone::parse("08123456"), Err(PhoneError::WrongLength)); // 8 local digits
        assert_eq!(Phone::parse("081234567"), Err(PhoneError::WrongLength)); // 9
        assert_eq!(e164("0812345678"), "+62812345678"); // 10
        assert_eq!(e164("0812345678901"), "+62812345678901"); // 13
        assert_eq!(Phone::parse("08123456789012"), Err(PhoneError::WrongLength)); // 14
    }

    #[test]
    fn errors_share_the_api_message() {
        assert_eq!(PhoneError::CODE, "NOMOR_TIDAK_VALID");
        assert_eq!(PhoneError::Empty.message(), PhoneError::WrongLength.message());
    }

    #[test]
    fn local_display_groups_digits_for_reading() {
        let display = |input: &str| Phone::parse(input).unwrap().local_display();
        assert_eq!(display("0812345678"), "0812-345-678");
        assert_eq!(display("08123456789"), "0812-3456-789");
        assert_eq!(display("081234567890"), "0812-3456-7890");
        assert_eq!(display("0812345678901"), "0812-3456-78901");
    }

    #[test]
    fn exposes_national_and_wa_me_forms() {
        let phone = Phone::parse("0812-3456-7890").unwrap();
        assert_eq!(phone.national(), "81234567890");
        assert_eq!(phone.wa_me_digits(), "6281234567890");
        assert_eq!(phone.to_string(), "+6281234567890");
        assert!(phone.as_str().len() <= 16, "fits tbm_users.phone varchar(16)");
    }
}
