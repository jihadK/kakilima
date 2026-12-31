//! Optimistic locking for edits that the seller and an Admin may make at the same time (products,
//! spots, schedules): the client sends back the `updated_at` it loaded; a different stored value
//! means someone else changed the item first → 409 `DATA_BERUBAH`. The Tersedia/Habis switch is
//! exempt (last write wins, one tap).

use jiff::Timestamp;

pub const CODE: &str = "DATA_BERUBAH";
pub const MESSAGE: &str = "Data ini baru saja diubah. Muat ulang lalu coba lagi.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the item was changed by someone else")]
pub struct Conflict;

impl Conflict {
    pub fn code(self) -> &'static str {
        CODE
    }

    pub fn status(self) -> u16 {
        409
    }

    pub fn message(self) -> &'static str {
        MESSAGE
    }
}

/// `expected = None` (not sent) skips the check. Compared to the microsecond, the precision of
/// `timestamptz`, so a value that went through the database and JSON still matches.
pub fn check(expected: Option<Timestamp>, stored: Timestamp) -> Result<(), Conflict> {
    match expected {
        Some(expected) if expected.as_microsecond() != stored.as_microsecond() => Err(Conflict),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ts(text: &str) -> Timestamp {
        text.parse().unwrap()
    }

    #[test]
    fn matching_or_absent_versions_pass() {
        let stored = ts("2026-12-31T09:02:00.123456Z");
        assert_eq!(check(None, stored), Ok(()));
        assert_eq!(check(Some(ts("2026-12-31T16:02:00.123456+07:00")), stored), Ok(()));
        // Nanoseconds below the database precision are ignored.
        assert_eq!(check(Some(ts("2026-12-31T09:02:00.123456789Z")), stored), Ok(()));
    }

    #[test]
    fn a_different_version_is_a_conflict() {
        let stored = ts("2026-12-31T09:02:00.123456Z");
        let error = check(Some(ts("2026-12-31T09:02:00.123455Z")), stored).unwrap_err();
        assert_eq!((error.status(), error.code()), (409, "DATA_BERUBAH"));
        assert_eq!(error.message(), MESSAGE);
    }
}
