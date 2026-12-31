//! Free-text names typed by people: the account name (AT-04, E05: 2–60) and the business name
//! (E07, W04: 2–60). Whitespace is trimmed and collapsed; length counts characters, not bytes.

pub const PERSON_NAME: Bounds = Bounds { min: 2, max: 60 };
pub const BUSINESS_NAME: Bounds = Bounds { min: 2, max: 60 };
/// W08 category name (`tbm_categories.name varchar(40)`); unique after normalizing (U44).
pub const CATEGORY_NAME: Bounds = Bounds { min: 2, max: 40 };

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bounds {
    pub min: usize,
    pub max: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum NameError {
    #[error("name is too short")]
    TooShort,
    #[error("name is too long")]
    TooLong,
    #[error("name contains control characters")]
    ControlCharacters,
}

/// Trims, collapses inner whitespace to single spaces, and checks the length.
pub fn normalize(input: &str, bounds: Bounds) -> Result<String, NameError> {
    if input.chars().any(|c| c.is_control() && !c.is_whitespace()) {
        return Err(NameError::ControlCharacters);
    }

    let name = input.split_whitespace().collect::<Vec<_>>().join(" ");
    let length = name.chars().count();
    if length < bounds.min {
        return Err(NameError::TooShort);
    }
    if length > bounds.max {
        return Err(NameError::TooLong);
    }

    Ok(name)
}

/// E05 `errors.name` message.
pub const PERSON_NAME_MESSAGE: &str = "Nama wajib diisi, 2–60 huruf.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn length_boundaries_follow_u18() {
        assert_eq!(normalize("D", PERSON_NAME), Err(NameError::TooShort));
        assert_eq!(normalize("Do", PERSON_NAME).unwrap(), "Do");
        assert_eq!(normalize(&"a".repeat(60), PERSON_NAME).unwrap().len(), 60);
        assert_eq!(normalize(&"a".repeat(61), PERSON_NAME), Err(NameError::TooLong));
    }

    #[test]
    fn whitespace_is_trimmed_and_collapsed_before_counting() {
        assert_eq!(
            normalize("  Bakso   Pak\tDarto  ", BUSINESS_NAME).unwrap(),
            "Bakso Pak Darto"
        );
        assert_eq!(normalize("   ", PERSON_NAME), Err(NameError::TooShort));
        assert_eq!(normalize(" a ", PERSON_NAME), Err(NameError::TooShort));
    }

    #[test]
    fn length_counts_characters_not_bytes() {
        assert_eq!(normalize(&"é".repeat(60), PERSON_NAME).unwrap().chars().count(), 60);
        assert!(normalize("Kopi ☕", BUSINESS_NAME).is_ok());
    }

    #[test]
    fn symbols_used_in_business_names_are_kept() {
        assert_eq!(
            normalize("Sate & Gule \"Pak #1\"", BUSINESS_NAME).unwrap(),
            "Sate & Gule \"Pak #1\""
        );
    }

    #[test]
    fn control_characters_are_rejected() {
        assert_eq!(
            normalize("Bak\u{0}so", BUSINESS_NAME),
            Err(NameError::ControlCharacters)
        );
        assert_eq!(
            normalize("Bak\u{1b}so", BUSINESS_NAME),
            Err(NameError::ControlCharacters)
        );
    }
}
