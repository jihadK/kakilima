//! Public photo copies (PLAN-02 AT2-25..AT2-28, KPT-158): stall, product, and spot photos are
//! served only as re-encoded JPEG copies (640 px and 160 px) on the public `media/` disk, under
//! random names. Originals of stall photos and every KTP photo stay on the private disk and are
//! never turned into a URL.
//!
//! Decoding and encoding the pixels is the image service's job (PT2-01); this module holds the
//! sizes, the paths, and the checks around them.

/// AT2-25: longest side of the two copies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Variant {
    /// E31 Detail Lapak, E32 `photo_urls`, spot photos, H24 preview.
    Medium,
    /// E30 cards and lists, H22 / W13 product rows.
    Small,
}

impl Variant {
    pub const ALL: [Self; 2] = [Self::Medium, Self::Small];

    pub fn max_side(self) -> u32 {
        match self {
            Self::Medium => 640,
            Self::Small => 160,
        }
    }
}

/// AT2-25: JPEG quality of the copies (about 80).
pub const JPEG_QUALITY: u8 = 80;

/// RK2-13: images above this many pixels are refused before decoding (422).
pub const MAX_PIXELS: u64 = 40_000_000;

/// AT2-27: the only prefix ever turned into a public URL.
pub const PUBLIC_PREFIX: &str = "media/";

/// AT2-27: message for a photo that cannot be read or copied.
pub const UNREADABLE_MESSAGE: &str = "Foto tidak bisa dibaca. Coba foto lain.";

/// Length of the random part of a file name (128 bits as lowercase hex).
pub const TOKEN_LEN: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Folder {
    Stall,
    Products,
    Spots,
}

impl Folder {
    pub fn path(self) -> &'static str {
        match self {
            Self::Stall => "media/stall",
            Self::Products => "media/products",
            Self::Spots => "media/spots",
        }
    }
}

/// The random part of a file name from 16 random bytes (the caller supplies a CSPRNG).
pub fn token(bytes: [u8; 16]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn is_valid_token(token: &str) -> bool {
    token.len() == TOKEN_LEN && token.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// `media/stall/{token}_640.jpg`. `None` for a token that is not [`TOKEN_LEN`] lowercase hex,
/// so no caller-controlled text reaches a path.
pub fn public_path(folder: Folder, token: &str, variant: Variant) -> Option<String> {
    is_valid_token(token).then(|| format!("{}/{token}_{}.jpg", folder.path(), variant.max_side()))
}

/// AT2-27: a stored path may become a URL only when it lies on the public disk; anything else
/// (private originals, KTP, traversal attempts) yields `None`.
pub fn public_url(base_url: &str, path: &str) -> Option<String> {
    let safe = path.starts_with(PUBLIC_PREFIX)
        && !path.contains("..")
        && !path.contains('\\')
        && !path.contains("//")
        && path
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'_' | b'-' | b'.'));
    safe.then(|| format!("{}/{path}", base_url.trim_end_matches('/')))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum MediaError {
    #[error("image has no pixels")]
    Empty,
    #[error("image has too many pixels")]
    TooManyPixels,
}

impl MediaError {
    pub fn message(self) -> &'static str {
        UNREADABLE_MESSAGE
    }
}

/// RK2-13: checked from the header before the full decode.
pub fn check_dimensions(width: u32, height: u32) -> Result<(), MediaError> {
    if width == 0 || height == 0 {
        return Err(MediaError::Empty);
    }
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(MediaError::TooManyPixels);
    }
    Ok(())
}

/// AT2-25: size of a copy whose longest side is at most `max_side`, keeping the ratio, never
/// enlarging, never cropping.
pub fn fit_within(width: u32, height: u32, max_side: u32) -> (u32, u32) {
    let longest = width.max(height);
    if longest <= max_side || longest == 0 {
        return (width, height);
    }
    let scale = |side: u32| {
        ((u64::from(side) * u64::from(max_side) + u64::from(longest) / 2) / u64::from(longest)).max(1) as u32
    };
    (scale(width), scale(height))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOKEN: &str = "3e8b1f0c6a2d4e7f9b5c0d1a2e3f4b5c";

    #[test]
    fn copies_are_640_and_160_pixels() {
        assert_eq!(Variant::Medium.max_side(), 640);
        assert_eq!(Variant::Small.max_side(), 160);
    }

    #[test]
    fn paths_use_random_names_in_the_public_folders() {
        assert_eq!(
            public_path(Folder::Stall, TOKEN, Variant::Medium).as_deref(),
            Some("media/stall/3e8b1f0c6a2d4e7f9b5c0d1a2e3f4b5c_640.jpg")
        );
        assert_eq!(
            public_path(Folder::Products, TOKEN, Variant::Small).as_deref(),
            Some("media/products/3e8b1f0c6a2d4e7f9b5c0d1a2e3f4b5c_160.jpg")
        );
        assert!(
            public_path(Folder::Spots, TOKEN, Variant::Medium)
                .unwrap()
                .starts_with("media/spots/")
        );
    }

    #[test]
    fn tokens_are_32_lowercase_hex_characters() {
        let t = token([0xab; 16]);
        assert_eq!(t, "ab".repeat(16));
        assert!(is_valid_token(&t));
        for bad in ["77", "../../sellers/ktp/1", &TOKEN.to_uppercase(), &format!("{TOKEN}0")] {
            assert!(!is_valid_token(bad), "{bad}");
            assert_eq!(public_path(Folder::Stall, bad, Variant::Small), None);
        }
    }

    #[test]
    fn only_public_paths_become_urls() {
        let base = "https://kakilima.example/";
        assert_eq!(
            public_url(base, "media/stall/abc_640.jpg").as_deref(),
            Some("https://kakilima.example/media/stall/abc_640.jpg")
        );
        for private in [
            "sellers/ktp/77.jpg",
            "sellers/stall/77.jpg",
            "media/../sellers/ktp/77.jpg",
            "media//x.jpg",
            "media\\x.jpg",
            "/media/x.jpg",
            "media/x.jpg?y",
            "",
        ] {
            assert_eq!(public_url(base, private), None, "{private}");
        }
    }

    #[test]
    fn copies_keep_the_ratio_and_never_grow() {
        assert_eq!(fit_within(4000, 3000, 640), (640, 480));
        assert_eq!(fit_within(3000, 4000, 160), (120, 160));
        assert_eq!(fit_within(500, 300, 640), (500, 300));
        assert_eq!(fit_within(640, 640, 640), (640, 640));
        assert_eq!(fit_within(10_000, 10, 160), (160, 1));
    }

    #[test]
    fn huge_or_empty_images_are_refused() {
        assert_eq!(check_dimensions(4000, 3000), Ok(()));
        assert_eq!(check_dimensions(8000, 5001), Err(MediaError::TooManyPixels));
        assert_eq!(check_dimensions(0, 10), Err(MediaError::Empty));
        assert_eq!(
            MediaError::TooManyPixels.message(),
            "Foto tidak bisa dibaca. Coba foto lain."
        );
    }
}
