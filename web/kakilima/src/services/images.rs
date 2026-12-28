//! Photo uploads (AT-23): JPG/PNG only, metadata such as EXIF location removed before storing.
//!
//! The project has no image decoder, so photos are not re-encoded here. The portal resizes and
//! re-encodes photos in the browser before upload; this module removes the metadata segments
//! the browser may have kept (or that arrive from another client) without touching pixel data.

use laravel::storage;

/// The `local` disk is `storage/app/private`; it is never served publicly.
pub const PRIVATE_DISK: &str = "local";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageKind {
    Jpeg,
    Png,
}

impl ImageKind {
    pub fn detect(bytes: &[u8]) -> Option<Self> {
        if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
            Some(Self::Jpeg)
        } else if bytes.starts_with(PNG_SIGNATURE) {
            Some(Self::Png)
        } else {
            None
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Jpeg => "jpg",
            Self::Png => "png",
        }
    }
}

const PNG_SIGNATURE: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// Returns the image without metadata, or `None` when the file is not a well-formed JPG/PNG.
pub fn strip_metadata(bytes: &[u8]) -> Option<(ImageKind, Vec<u8>)> {
    let kind = ImageKind::detect(bytes)?;
    let stripped = match kind {
        ImageKind::Jpeg => strip_jpeg(bytes)?,
        ImageKind::Png => strip_png(bytes)?,
    };
    Some((kind, stripped))
}

/// Drops APP1 (EXIF/XMP), APP13 (IPTC) and comment segments before the image data.
fn strip_jpeg(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(bytes.len());
    out.extend_from_slice(&bytes[..2]);
    let mut i = 2;

    loop {
        if i + 1 >= bytes.len() || bytes[i] != 0xFF {
            return None;
        }
        let marker = bytes[i + 1];
        if marker == 0xFF {
            i += 1;
            continue;
        }
        if marker == 0xD9 {
            out.extend_from_slice(&bytes[i..i + 2]);
            return Some(out);
        }
        if (0xD0..=0xD7).contains(&marker) || marker == 0x01 {
            out.extend_from_slice(&bytes[i..i + 2]);
            i += 2;
            continue;
        }
        if i + 4 > bytes.len() {
            return None;
        }
        let length = usize::from(u16::from_be_bytes([bytes[i + 2], bytes[i + 3]]));
        if length < 2 || i + 2 + length > bytes.len() {
            return None;
        }
        let end = i + 2 + length;
        if marker == 0xDA {
            // Start of scan: copy the entropy-coded data up to the next real marker, then keep
            // parsing (progressive JPEGs have several scans). Whatever follows EOI is dropped:
            // phones append Multi-Picture images there, each with its own EXIF (GPS included).
            let scan_end = entropy_data_end(bytes, end);
            out.extend_from_slice(&bytes[i..scan_end]);
            if scan_end >= bytes.len() {
                return Some(out);
            }
            i = scan_end;
            continue;
        }
        let multi_picture = marker == 0xE2 && bytes[i + 4..end].starts_with(b"MPF\0");
        if !matches!(marker, 0xE1 | 0xED | 0xFE) && !multi_picture {
            out.extend_from_slice(&bytes[i..end]);
        }
        i = end;
    }
}

/// Index of the first marker after entropy-coded data starting at `from` (`0xFF00` stuffing and
/// restart markers belong to the data), or the end of the file.
fn entropy_data_end(bytes: &[u8], from: usize) -> usize {
    let mut j = from;
    while j + 1 < bytes.len() {
        if bytes[j] == 0xFF {
            let next = bytes[j + 1];
            if next == 0x00 || (0xD0..=0xD7).contains(&next) {
                j += 2;
                continue;
            }
            if next != 0xFF {
                return j;
            }
        }
        j += 1;
    }
    bytes.len()
}

/// Drops `eXIf` and text/time chunks.
fn strip_png(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(bytes.len());
    out.extend_from_slice(PNG_SIGNATURE);
    let mut i = PNG_SIGNATURE.len();

    while i < bytes.len() {
        if i + 8 > bytes.len() {
            return None;
        }
        let length = usize::try_from(u32::from_be_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]])).ok()?;
        let end = i.checked_add(12)?.checked_add(length)?;
        if end > bytes.len() {
            return None;
        }
        let kind = &bytes[i + 4..i + 8];
        if !matches!(kind, b"eXIf" | b"tEXt" | b"zTXt" | b"iTXt" | b"tIME") {
            out.extend_from_slice(&bytes[i..end]);
        }
        if kind == b"IEND" {
            return Some(out);
        }
        i = end;
    }

    None
}

/// Stores a stripped photo under `directory` on the private disk with a random name.
pub async fn store_private(directory: &str, kind: ImageKind, bytes: &[u8]) -> laravel::Result<String> {
    let path = format!("{directory}/{}.{}", laravel::str::random(32), kind.extension());

    storage::disk(PRIVATE_DISK)?.put(&path, bytes).await?;

    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jpeg_exif_segment_is_removed() {
        let mut jpeg = vec![0xFF, 0xD8];
        jpeg.extend_from_slice(&[0xFF, 0xE0, 0x00, 0x04, 0x4A, 0x46]);
        jpeg.extend_from_slice(&[0xFF, 0xE1, 0x00, 0x06, b'E', b'x', b'i', b'f']);
        jpeg.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x02, 0x11, 0x22, 0xFF, 0xD9]);

        let (kind, out) = strip_metadata(&jpeg).expect("valid jpeg");

        assert_eq!(kind, ImageKind::Jpeg);
        assert!(!out.windows(4).any(|w| w == b"Exif"));
        assert!(out.starts_with(&[0xFF, 0xD8, 0xFF, 0xE0]));
        assert!(out.ends_with(&[0x11, 0x22, 0xFF, 0xD9]));
    }

    #[test]
    fn jpeg_data_after_the_end_marker_and_multi_picture_index_are_removed() {
        let mut jpeg = vec![0xFF, 0xD8];
        jpeg.extend_from_slice(&[0xFF, 0xE2, 0x00, 0x08, b'M', b'P', b'F', 0x00, 0x01, 0x02]);
        jpeg.extend_from_slice(&[0xFF, 0xE2, 0x00, 0x06, b'I', b'C', b'C', b'_']);
        jpeg.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x02, 0x11, 0xFF, 0x00, 0xFF, 0xD0, 0x22, 0xFF, 0xD9]);
        // A second picture appended by the camera, with its own EXIF block.
        jpeg.extend_from_slice(&[0xFF, 0xD8, 0xFF, 0xE1, 0x00, 0x06, b'E', b'x', b'i', b'f', 0xFF, 0xD9]);

        let (_, out) = strip_metadata(&jpeg).expect("valid jpeg");

        assert!(!out.windows(4).any(|w| w == b"Exif"));
        assert!(!out.windows(3).any(|w| w == b"MPF"));
        assert!(out.windows(4).any(|w| w == b"ICC_"), "colour profiles stay");
        assert!(out.ends_with(&[0x11, 0xFF, 0x00, 0xFF, 0xD0, 0x22, 0xFF, 0xD9]));
    }

    #[test]
    fn progressive_jpeg_scans_are_all_kept() {
        let mut jpeg = vec![0xFF, 0xD8];
        jpeg.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x02, 0x11, 0x12]);
        jpeg.extend_from_slice(&[0xFF, 0xC4, 0x00, 0x03, 0x33]);
        jpeg.extend_from_slice(&[0xFF, 0xE1, 0x00, 0x06, b'E', b'x', b'i', b'f']);
        jpeg.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x02, 0x44, 0x45, 0xFF, 0xD9]);

        let (_, out) = strip_metadata(&jpeg).expect("valid jpeg");

        let mut expected = vec![0xFF, 0xD8];
        expected.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x02, 0x11, 0x12]);
        expected.extend_from_slice(&[0xFF, 0xC4, 0x00, 0x03, 0x33]);
        expected.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x02, 0x44, 0x45, 0xFF, 0xD9]);
        assert_eq!(out, expected);
    }

    #[test]
    fn png_exif_chunk_is_removed() {
        let mut png = PNG_SIGNATURE.to_vec();
        png.extend_from_slice(&[0, 0, 0, 1]);
        png.extend_from_slice(b"eXIf");
        png.extend_from_slice(&[7, 0, 0, 0, 0]);
        png.extend_from_slice(&[0, 0, 0, 0]);
        png.extend_from_slice(b"IEND");
        png.extend_from_slice(&[0, 0, 0, 0]);

        let (_, out) = strip_metadata(&png).expect("valid png");

        assert!(!out.windows(4).any(|w| w == b"eXIf"));
        assert!(out.windows(4).any(|w| w == b"IEND"));
    }

    #[test]
    fn other_files_are_rejected() {
        assert!(strip_metadata(b"<svg></svg>").is_none());
        assert!(strip_metadata(&[0xFF, 0xD8, 0xFF]).is_none());
    }
}
