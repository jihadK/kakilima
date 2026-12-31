//! Area search for H15 / E19 (AT-28, KPT-117): official Kemendagri villages and districts (D-23),
//! and an optional free-text name when the place is not on the list.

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

/// E19 `limit` outside `1..=LIMIT_MAX` or not a whole number (spec 0.3.1: 422, not clamped).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("limit is outside 1..=20")]
pub struct AreaLimitError;

impl AreaLimitError {
    pub fn message(self) -> &'static str {
        "Jumlah hasil harus 1 sampai 20."
    }
}

/// E19 `limit` as sent in the query string; blank or missing means [`LIMIT_DEFAULT`].
pub fn parse_limit(input: Option<&str>) -> Result<u32, AreaLimitError> {
    let Some(text) = input.map(str::trim).filter(|text| !text.is_empty()) else {
        return Ok(LIMIT_DEFAULT);
    };
    if !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(AreaLimitError);
    }
    text.parse::<u32>()
        .ok()
        .filter(|limit| (1..=LIMIT_MAX).contains(limit))
        .ok_or(AreaLimitError)
}

/// How a normalized E19 query is matched against `tbm_areas.search_text` (which starts with the
/// area's own name, then its district, city and province).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchTerms {
    /// The first word must start the area's name. Matched as the byte range `[from, to)` so the
    /// `text_pattern_ops` index is used even with a generic prepared plan (`~>=~` / `~<~`).
    pub from: String,
    pub to: String,
    /// `LIKE` patterns every other word must match, at the start of any word of `search_text`.
    /// Never empty (`["%"]` when the query is one word) so it can be bound as a list.
    pub other_words: Vec<String>,
    /// `LIKE` pattern of an area whose name is exactly the first word; listed first.
    pub exact_name: String,
}

/// Most words looked at; the rest are ignored.
pub const QUERY_MAX_WORDS: usize = 5;

impl SearchTerms {
    pub fn new(normalized: &str) -> Self {
        let mut words = normalized.split_whitespace().take(QUERY_MAX_WORDS);
        let first = words.next().unwrap_or_default().to_owned();
        let mut other_words: Vec<String> = words.map(|word| format!("% {word}%")).collect();
        if other_words.is_empty() {
            other_words.push("%".to_owned());
        }

        Self {
            to: prefix_upper_bound(&first),
            exact_name: format!("{first} %"),
            from: first,
            other_words,
        }
    }
}

/// The smallest string greater than every string that starts with `prefix`, in byte order: the
/// last character moved one code point up. UTF-8 keeps code point order, so this also holds
/// byte-wise. Normalized queries contain only letters, digits and spaces.
fn prefix_upper_bound(prefix: &str) -> String {
    let mut chars: Vec<char> = prefix.chars().collect();
    while let Some(last) = chars.pop() {
        if let Some(next) = (u32::from(last) + 1..=u32::from(char::MAX)).find_map(char::from_u32) {
            chars.push(next);
            return chars.into_iter().collect();
        }
    }
    char::MAX.to_string()
}

/// E19 `level`: the two levels E19 searches (D-23). Provinces and cities only appear as parent
/// text in the label.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AreaLevel {
    /// Listed first in E19 results.
    Kelurahan,
    Kecamatan,
}

impl AreaLevel {
    pub const SEARCHED: [Self; 2] = [Self::Kelurahan, Self::Kecamatan];

    /// `tbm_areas.level` and E19 `level`.
    pub fn code(self) -> &'static str {
        match self {
            Self::Kelurahan => "KELURAHAN",
            Self::Kecamatan => "KECAMATAN",
        }
    }

    /// `None` for `PROVINSI` / `KABKOTA`, which E19 does not return.
    pub fn parse(code: &str) -> Option<Self> {
        Self::SEARCHED.into_iter().find(|level| level.code() == code)
    }
}

/// `"Sukajadi, Kec. Sukajadi, Kota Bandung"` — `city_name` already carries "Kota"/"Kab." in the
/// official data.
pub fn display_label(name: &str, district_name: &str, city_name: &str) -> String {
    format!("{name}, Kec. {district_name}, {city_name}")
}

/// E19 label of a KECAMATAN row: `"Kec. Sukajadi, Kota Bandung"`.
pub fn district_label(district_name: &str, city_name: &str) -> String {
    format!("Kec. {district_name}, {city_name}")
}

/// E19 label for either level; `district_name` is the row's own name for a KECAMATAN.
pub fn label_for(level: AreaLevel, name: &str, district_name: &str, city_name: &str) -> String {
    match level {
        AreaLevel::Kelurahan => display_label(name, district_name, city_name),
        AreaLevel::Kecamatan => district_label(district_name, city_name),
    }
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
    fn limits_default_to_10_and_outside_1_to_20_are_refused() {
        assert_eq!(parse_limit(None), Ok(10));
        assert_eq!(parse_limit(Some("")), Ok(10));
        assert_eq!(parse_limit(Some("1")), Ok(1));
        assert_eq!(parse_limit(Some("20")), Ok(20));
        for bad in ["0", "21", "500", "-1", "2.5", "abc", "+5", "99999999999"] {
            assert_eq!(parse_limit(Some(bad)), Err(AreaLimitError), "{bad:?}");
        }
        assert_eq!(AreaLimitError.message(), "Jumlah hasil harus 1 sampai 20.");
    }

    #[test]
    fn the_first_word_is_a_name_prefix_and_the_rest_may_be_anywhere() {
        let one = SearchTerms::new("sukajadi");
        assert_eq!((one.from.as_str(), one.to.as_str()), ("sukajadi", "sukajadj"));
        assert_eq!(one.other_words, vec!["%".to_owned()]);
        assert_eq!(one.exact_name, "sukajadi %");

        let two = SearchTerms::new("sukajadi bandung");
        assert_eq!(two.from, "sukajadi");
        assert_eq!(two.other_words, vec!["% bandung%".to_owned()]);

        let many = SearchTerms::new("a b c d e f g");
        assert_eq!(many.other_words.len(), QUERY_MAX_WORDS - 1);
    }

    #[test]
    fn prefix_bounds_cover_every_continuation() {
        let to = prefix_upper_bound("suk");
        for name in ["suk", "suka", "sukz", "suk\u{00e9}", "suk\u{10ffff}"] {
            assert!(name >= "suk" && name < to.as_str(), "{name}");
        }
        assert!("sul" >= to.as_str());
        assert_eq!(prefix_upper_bound("az"), "a{");
        assert_eq!(prefix_upper_bound("\u{d7ff}"), "\u{e000}", "surrogates are skipped");
    }

    #[test]
    fn labels_join_village_district_and_city() {
        assert_eq!(
            display_label("Sukajadi", "Sukajadi", "Kota Bandung"),
            "Sukajadi, Kec. Sukajadi, Kota Bandung"
        );
    }

    #[test]
    fn d23_villages_and_districts_are_searched_villages_first() {
        assert_eq!(AreaLevel::parse("KELURAHAN"), Some(AreaLevel::Kelurahan));
        assert_eq!(AreaLevel::parse("KECAMATAN"), Some(AreaLevel::Kecamatan));
        assert_eq!(AreaLevel::parse("KABKOTA"), None);
        assert_eq!(AreaLevel::parse("PROVINSI"), None);
        assert!(AreaLevel::Kelurahan < AreaLevel::Kecamatan);
        assert_eq!(
            label_for(AreaLevel::Kecamatan, "Sukajadi", "Sukajadi", "Kota Bandung"),
            "Kec. Sukajadi, Kota Bandung"
        );
        assert_eq!(
            label_for(AreaLevel::Kelurahan, "Pasteur", "Sukajadi", "Kota Bandung"),
            "Pasteur, Kec. Sukajadi, Kota Bandung"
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
