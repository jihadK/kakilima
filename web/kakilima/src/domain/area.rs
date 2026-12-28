//! Area search for H15 / E19 (AT-28, KPT-117): official Kemendagri villages, and an optional
//! free-text name when the place is not on the list.

/// E19 `q`: at least 3 letters (§7.2 E19).
pub const QUERY_MIN_CHARS: usize = 3;
pub const QUERY_MAX_CHARS: usize = 80;

/// E19 `limit` default and maximum.
pub const LIMIT_DEFAULT: u32 = 10;
pub const LIMIT_MAX: u32 = 20;

/// A free-text area name kept with the chosen official area (KPT-117).
pub const CUSTOM_NAME_MIN_CHARS: usize = 2;
pub const CUSTOM_NAME_MAX_CHARS: usize = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AreaQueryError {
    #[error("query is too short")]
    TooShort,
    #[error("query is too long")]
    TooLong,
}

impl AreaQueryError {
    pub fn message(self) -> &'static str {
        match self {
            Self::TooShort => "Ketik minimal 3 huruf nama daerah.",
            Self::TooLong => "Nama daerah terlalu panjang.",
        }
    }
}

/// The form stored in `tbm_areas.search_text`: lower case, punctuation removed, single spaces.
/// `Kec.` / `Kab.` style dots and dashes become spaces so "suka-jadi" still finds "suka jadi".
pub fn search_text(input: &str) -> String {
    input
        .chars()
        .map(|c| {
            if c.is_alphanumeric() {
                c.to_lowercase().next().unwrap_or(c)
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Normalizes E19 `q` into the same form as `search_text`. Counts letters and digits only, so
/// "s.u" is still too short.
pub fn normalize_query(q: &str) -> Result<String, AreaQueryError> {
    let normalized = search_text(q);
    let significant = normalized.chars().filter(|c| c.is_alphanumeric()).count();
    if significant < QUERY_MIN_CHARS {
        return Err(AreaQueryError::TooShort);
    }
    if normalized.chars().count() > QUERY_MAX_CHARS {
        return Err(AreaQueryError::TooLong);
    }

    Ok(normalized)
}

/// E19 `limit`, clamped to `1..=LIMIT_MAX`.
pub fn clamp_limit(limit: Option<u32>) -> u32 {
    limit.unwrap_or(LIMIT_DEFAULT).clamp(1, LIMIT_MAX)
}

/// `"Sukajadi, Kec. Sukajadi, Kota Bandung"` — `city_name` already carries "Kota"/"Kab." in the
/// official data.
pub fn display_label(name: &str, district_name: &str, city_name: &str) -> String {
    format!("{name}, Kec. {district_name}, {city_name}")
}

/// Validates the optional free-text area name (trimmed, 2–80 characters); `None` when blank.
pub fn custom_name(input: Option<&str>) -> Result<Option<String>, super::name::NameError> {
    match input.map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok(None),
        Some(value) => super::name::normalize(
            value,
            super::name::Bounds {
                min: CUSTOM_NAME_MIN_CHARS,
                max: CUSTOM_NAME_MAX_CHARS,
            },
        )
        .map(Some),
    }
}

#[cfg(test)]
mod tests {
    use super::super::name::NameError;
    use super::*;

    #[test]
    fn search_text_is_lower_case_without_punctuation() {
        assert_eq!(
            search_text("Sukajadi, Kec. Sukajadi, Kota Bandung"),
            "sukajadi kec sukajadi kota bandung"
        );
        assert_eq!(search_text("  Suka-Jadi  "), "suka jadi");
        assert_eq!(search_text("Ujung Pandang Baru (UPB)"), "ujung pandang baru upb");
    }

    #[test]
    fn queries_need_three_letters() {
        assert_eq!(normalize_query("suk").unwrap(), "suk");
        assert_eq!(normalize_query("  SukaJadi ").unwrap(), "sukajadi");
        assert_eq!(normalize_query("su"), Err(AreaQueryError::TooShort));
        assert_eq!(normalize_query("s.u"), Err(AreaQueryError::TooShort));
        assert_eq!(normalize_query("   "), Err(AreaQueryError::TooShort));
        assert_eq!(normalize_query("..."), Err(AreaQueryError::TooShort));
        assert_eq!(AreaQueryError::TooShort.message(), "Ketik minimal 3 huruf nama daerah.");
    }

    #[test]
    fn overly_long_queries_are_rejected() {
        assert!(normalize_query(&"a".repeat(80)).is_ok());
        assert_eq!(normalize_query(&"a".repeat(81)), Err(AreaQueryError::TooLong));
    }

    #[test]
    fn limits_default_and_clamp() {
        assert_eq!(clamp_limit(None), 10);
        assert_eq!(clamp_limit(Some(0)), 1);
        assert_eq!(clamp_limit(Some(5)), 5);
        assert_eq!(clamp_limit(Some(500)), 20);
    }

    #[test]
    fn labels_join_village_district_and_city() {
        assert_eq!(
            display_label("Sukajadi", "Sukajadi", "Kota Bandung"),
            "Sukajadi, Kec. Sukajadi, Kota Bandung"
        );
    }

    #[test]
    fn custom_names_are_optional_and_bounded() {
        assert_eq!(custom_name(None), Ok(None));
        assert_eq!(custom_name(Some("   ")), Ok(None));
        assert_eq!(
            custom_name(Some(" Kampung  Rambutan ")),
            Ok(Some("Kampung Rambutan".to_owned()))
        );
        assert_eq!(custom_name(Some("a")), Err(NameError::TooShort));
        assert_eq!(custom_name(Some(&"a".repeat(81))), Err(NameError::TooLong));
    }
}
