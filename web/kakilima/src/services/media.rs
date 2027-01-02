//! Public photo copies (PLAN-02 AT2-25..AT2-28, KPT-158, PT2-01).
//!
//! Every stall, product, and spot photo that buyers may see is decoded, turned upright (EXIF
//! orientation), flattened onto white, scaled to 640 px and 160 px on the longest side (never
//! enlarged), and re-encoded as baseline JPEG. Re-encoding from pixels is what guarantees that no
//! EXIF/XMP/ICC/comment (GPS included) reaches the public disk. The copies get a random name on the
//! `media` disk (served at `/media/…`); the private disk is never touched here, and KTP photos
//! never come through this module.
//!
//! Decoding uses the pure-Rust `image` crate (JPEG via `zune-jpeg`, PNG, WEBP): no system library.

use std::io::Cursor;

use image::codecs::jpeg::JpegEncoder;
use image::imageops::{self, FilterType};
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Rgb, RgbImage};
use laravel::storage;

use crate::config::lapak::Lapak;
use crate::domain::media::{self, Folder, Variant};

/// The public disk for copies (`src/config/filesystems.rs`).
pub const DISK: &str = "media";

/// AT2-09: uploads above 5 MB are refused before decoding.
pub const MAX_UPLOAD_BYTES: usize = 5 * 1024 * 1024;

/// Why an uploaded photo was refused; the messages are the portal's (SPEC-PLAN-02-admin W13).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PhotoError {
    #[error("not a JPG, PNG or WEBP file")]
    NotImage,
    #[error("larger than 5 MB")]
    TooLarge,
    /// AT2-27: decoding or encoding failed, or the image has no / too many pixels.
    #[error("the image cannot be read")]
    Unreadable,
}

impl PhotoError {
    pub fn message(self, file_name: &str) -> String {
        let name = if file_name.trim().is_empty() {
            "Foto"
        } else {
            file_name.trim()
        };
        match self {
            Self::NotImage => format!("{name} bukan foto JPG, PNG, atau WEBP."),
            Self::TooLarge => format!("{name} lebih dari 5 MB. Pilih foto lain atau perkecil dulu."),
            Self::Unreadable => media::UNREADABLE_MESSAGE.to_owned(),
        }
    }
}

/// One uploaded photo as received.
#[derive(Debug, Clone)]
pub struct Upload {
    pub name: String,
    pub bytes: Vec<u8>,
}

/// Stored public paths (relative to the `media/` prefix, as kept in the database).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Copies {
    /// 640 px
    pub medium: String,
    /// 160 px
    pub small: String,
}

impl Copies {
    pub fn paths(&self) -> [String; 2] {
        [self.medium.clone(), self.small.clone()]
    }
}

/// The two encoded JPEGs and their sizes.
#[derive(Debug, Clone)]
pub struct Rendered {
    pub medium: Vec<u8>,
    pub small: Vec<u8>,
    pub medium_size: (u32, u32),
    pub small_size: (u32, u32),
}

fn supported(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0xFF, 0xD8, 0xFF])
        || bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A])
        || (bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP")
}

/// Size and type checks done before any decoding.
pub fn check_upload(bytes: &[u8]) -> Result<(), PhotoError> {
    if bytes.len() > MAX_UPLOAD_BYTES {
        return Err(PhotoError::TooLarge);
    }
    if !supported(bytes) {
        return Err(PhotoError::NotImage);
    }
    Ok(())
}

fn reader_is_jpeg(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0xFF, 0xD8, 0xFF])
}

/// BUG-008 / AT2-27: `image` runs zune-jpeg leniently, so a file cut off mid-scan still decodes
/// (the missing rows come out grey). Decoding once more in strict mode refuses truncated or
/// corrupt entropy data. PNG and WEBP decoders already fail on a short file.
fn check_jpeg_complete(bytes: &[u8]) -> Result<(), PhotoError> {
    let options = zune_core::options::DecoderOptions::default()
        .set_strict_mode(true)
        .set_max_width(usize::MAX)
        .set_max_height(usize::MAX);
    zune_jpeg::JpegDecoder::new_with_options(zune_core::bytestream::ZCursor::new(bytes), options)
        .decode()
        .map(drop)
        .map_err(|_| PhotoError::Unreadable)
}

/// Decodes, orients, scales, and encodes both copies. CPU-bound: call through [`store_copies`].
pub fn render(bytes: &[u8]) -> Result<Rendered, PhotoError> {
    check_upload(bytes)?;
    let reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| PhotoError::Unreadable)?;
    if !matches!(
        reader.format(),
        Some(ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::WebP)
    ) {
        return Err(PhotoError::NotImage);
    }
    let mut decoder = reader.into_decoder().map_err(|_| PhotoError::Unreadable)?;
    let (width, height) = decoder.dimensions();
    media::check_dimensions(width, height).map_err(|_| PhotoError::Unreadable)?;
    if reader_is_jpeg(bytes) {
        check_jpeg_complete(bytes)?;
    }
    let orientation = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut picture = DynamicImage::from_decoder(decoder).map_err(|_| PhotoError::Unreadable)?;
    picture.apply_orientation(orientation);
    let flat = flatten(&picture);

    let (w, h) = flat.dimensions();
    let (mw, mh) = media::fit_within(w, h, Variant::Medium.max_side());
    let medium_image = if (mw, mh) == (w, h) {
        flat
    } else {
        imageops::resize(&flat, mw, mh, FilterType::Triangle)
    };
    let (sw, sh) = media::fit_within(mw, mh, Variant::Small.max_side());
    let small_image = if (sw, sh) == (mw, mh) {
        medium_image.clone()
    } else {
        imageops::resize(&medium_image, sw, sh, FilterType::Triangle)
    };

    Ok(Rendered {
        medium: encode(&medium_image)?,
        small: encode(&small_image)?,
        medium_size: (mw, mh),
        small_size: (sw, sh),
    })
}

/// The private original of a stall photo (AT2-25: kept for Admin review): JPG/PNG keep their
/// pixels with metadata removed (`services::images`); WEBP, which that module cannot strip, is
/// re-encoded once at full size as JPEG. Returns the path on the private disk.
pub async fn store_private_original(directory: &str, bytes: &[u8]) -> laravel::Result<Result<String, PhotoError>> {
    if let Err(error) = check_upload(bytes) {
        return Ok(Err(error));
    }
    if let Some((kind, clean)) = crate::services::images::strip_metadata(bytes) {
        return Ok(Ok(
            crate::services::images::store_private(directory, kind, &clean).await?
        ));
    }
    let owned = bytes.to_vec();
    let encoded = tokio::task::spawn_blocking(move || -> Result<Vec<u8>, PhotoError> {
        let picture = image::load_from_memory(&owned).map_err(|_| PhotoError::Unreadable)?;
        media::check_dimensions(picture.width(), picture.height()).map_err(|_| PhotoError::Unreadable)?;
        encode(&flatten(&picture))
    })
    .await
    .map_err(|error| laravel::Error::msg(error.to_string()))?;
    match encoded {
        Ok(jpeg) => Ok(Ok(crate::services::images::store_private(
            directory,
            crate::services::images::ImageKind::Jpeg,
            &jpeg,
        )
        .await?)),
        Err(error) => Ok(Err(error)),
    }
}

/// Transparent pixels become white, so a PNG logo does not turn black in JPEG.
fn flatten(picture: &DynamicImage) -> RgbImage {
    if !picture.color().has_alpha() {
        return picture.to_rgb8();
    }
    let rgba = picture.to_rgba8();
    let mut out = RgbImage::new(rgba.width(), rgba.height());
    for (x, y, pixel) in rgba.enumerate_pixels() {
        let [r, g, b, a] = pixel.0;
        let blend = |c: u8| ((u16::from(c) * u16::from(a) + 255 * (255 - u16::from(a))) / 255) as u8;
        out.put_pixel(x, y, Rgb([blend(r), blend(g), blend(b)]));
    }
    out
}

fn encode(picture: &RgbImage) -> Result<Vec<u8>, PhotoError> {
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut out, media::JPEG_QUALITY)
        .encode_image(picture)
        .map_err(|_| PhotoError::Unreadable)?;
    Ok(out)
}

fn random_token() -> laravel::Result<String> {
    let mut bytes = [0_u8; 16];
    for chunk in bytes.chunks_mut(4) {
        let word = getrandom::u32().map_err(|error| laravel::Error::msg(error.to_string()))?;
        chunk.copy_from_slice(&word.to_le_bytes()[..chunk.len()]);
    }
    Ok(media::token(bytes))
}

/// `media/stall/x_640.jpg` (database) → `stall/x_640.jpg` (the `media` disk's root is `media/`).
fn disk_path(path: &str) -> Option<&str> {
    media::public_url("", path)?;
    path.strip_prefix(media::PUBLIC_PREFIX)
}

/// AT2-25/26: renders both copies off the async runtime and writes them under random names.
/// `Ok(Err(_))` = the photo is refused (422); nothing was written.
pub async fn store_copies(folder: Folder, bytes: Vec<u8>) -> laravel::Result<Result<Copies, PhotoError>> {
    let rendered = tokio::task::spawn_blocking(move || render(&bytes))
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    let rendered = match rendered {
        Ok(rendered) => rendered,
        Err(error) => return Ok(Err(error)),
    };

    let token = random_token()?;
    let unreadable = || laravel::Error::msg("random token produced an invalid media path");
    let medium = media::public_path(folder, &token, Variant::Medium).ok_or_else(unreadable)?;
    let small = media::public_path(folder, &token, Variant::Small).ok_or_else(unreadable)?;

    let disk = storage::disk(DISK)?;
    disk.put(disk_path(&medium).ok_or_else(unreadable)?, rendered.medium)
        .await?;
    disk.put(disk_path(&small).ok_or_else(unreadable)?, rendered.small)
        .await?;

    Ok(Ok(Copies { medium, small }))
}

/// Processes several uploads; stops at the first refused one and removes what it already wrote.
/// The error carries the index of the refused file.
pub async fn store_many(
    folder: Folder,
    uploads: &[Upload],
) -> laravel::Result<Result<Vec<Copies>, (usize, PhotoError)>> {
    let mut stored = Vec::with_capacity(uploads.len());
    for (index, upload) in uploads.iter().enumerate() {
        if let Err(error) = check_upload(&upload.bytes) {
            delete_now(stored.iter().flat_map(Copies::paths)).await?;
            return Ok(Err((index, error)));
        }
    }
    for (index, upload) in uploads.iter().enumerate() {
        match store_copies(folder, upload.bytes.clone()).await? {
            Ok(copies) => stored.push(copies),
            Err(error) => {
                delete_now(stored.iter().flat_map(Copies::paths)).await?;
                return Ok(Err((index, error)));
            }
        }
    }
    Ok(Ok(stored))
}

/// AT2-27: the URL of a public copy; `None` for a missing path or anything outside `media/`.
pub async fn url(path: Option<&str>) -> laravel::Result<Option<String>> {
    let Some(relative) = path.and_then(disk_path) else {
        return Ok(None);
    };
    Ok(Some(storage::disk(DISK)?.url(relative).await?))
}

/// Deletes public copies right away (used to undo a failed save). Missing files are fine.
pub async fn delete_now(paths: impl IntoIterator<Item = String>) -> laravel::Result<()> {
    let disk = storage::disk(DISK)?;
    for path in paths {
        if let Some(relative) = disk_path(&path) {
            disk.delete(relative).await?;
        }
    }
    Ok(())
}

/// AT2-28 / J2-05: queue removal of replaced copies (and replaced private stall originals) after
/// the configured delay, so cached E30/E31 responses can still load the old URL for a while.
pub async fn delete_later(public: Vec<String>, private: Vec<String>) -> laravel::Result<()> {
    if public.is_empty() && private.is_empty() {
        return Ok(());
    }
    let minutes = i64::from(Lapak::current().media_delete_delay_minutes);
    crate::jobs::DeleteUnusedMedia { public, private }
        .dispatch()
        .delay(laravel::time::SignedDuration::from_mins(minutes))
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgba};

    fn png(width: u32, height: u32) -> Vec<u8> {
        let image: ImageBuffer<Rgba<u8>, Vec<u8>> = ImageBuffer::from_pixel(width, height, Rgba([200, 30, 30, 128]));
        let mut out = Vec::new();
        DynamicImage::ImageRgba8(image)
            .write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
            .unwrap();
        out
    }

    fn jpeg_with_exif(width: u32, height: u32) -> Vec<u8> {
        let image = RgbImage::from_pixel(width, height, Rgb([10, 120, 200]));
        let mut plain = Vec::new();
        JpegEncoder::new_with_quality(&mut plain, 90)
            .encode_image(&image)
            .unwrap();
        // Splice an APP1 Exif segment carrying a fake GPS marker after SOI.
        let payload = b"Exif\0\0GPSLatitude-6.8902";
        let length = u16::try_from(payload.len() + 2).unwrap().to_be_bytes();
        let mut out = vec![0xFF, 0xD8, 0xFF, 0xE1, length[0], length[1]];
        out.extend_from_slice(payload);
        out.extend_from_slice(&plain[2..]);
        out
    }

    #[test]
    fn copies_are_scaled_jpegs_without_metadata() {
        let rendered = render(&jpeg_with_exif(1600, 1200)).unwrap();
        assert_eq!(rendered.medium_size, (640, 480));
        assert_eq!(rendered.small_size, (160, 120));
        for bytes in [&rendered.medium, &rendered.small] {
            assert!(bytes.starts_with(&[0xFF, 0xD8]));
            assert!(!bytes.windows(4).any(|w| w == b"Exif"));
            assert!(!bytes.windows(3).any(|w| w == b"GPS"));
        }
        let decoded = image::load_from_memory(&rendered.medium).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (640, 480));
    }

    #[test]
    fn small_pictures_are_never_enlarged() {
        let rendered = render(&png(500, 300)).unwrap();
        assert_eq!(rendered.medium_size, (500, 300));
        assert_eq!(rendered.small_size, (160, 96));
        // Half-transparent red over white, not over black.
        let pixel = image::load_from_memory(&rendered.medium)
            .unwrap()
            .to_rgb8()
            .get_pixel(10, 10)
            .0;
        assert!(pixel[1] > 100, "{pixel:?}");
    }

    #[test]
    fn non_images_and_broken_files_are_refused() {
        assert_eq!(render(b"<svg></svg>").unwrap_err(), PhotoError::NotImage);
        assert_eq!(
            render(&[0xFF, 0xD8, 0xFF, 0x00, 0x01]).unwrap_err(),
            PhotoError::Unreadable
        );
        let mut too_big = vec![0xFF, 0xD8, 0xFF];
        too_big.resize(MAX_UPLOAD_BYTES + 1, 0);
        assert_eq!(check_upload(&too_big).unwrap_err(), PhotoError::TooLarge);
        assert_eq!(
            PhotoError::TooLarge.message("gerobak.jpg"),
            "gerobak.jpg lebih dari 5 MB. Pilih foto lain atau perkecil dulu."
        );
    }

    fn photo_jpeg(width: u32, height: u32) -> Vec<u8> {
        let image = RgbImage::from_fn(width, height, |x, y| Rgb([(x % 256) as u8, (y % 256) as u8, 90]));
        let mut out = Vec::new();
        JpegEncoder::new_with_quality(&mut out, 85)
            .encode_image(&image)
            .unwrap();
        out
    }

    /// BUG-008: a JPEG cut off mid-scan must be refused, not rendered half grey.
    #[test]
    fn truncated_photos_are_refused() {
        let whole = photo_jpeg(800, 600);
        assert!(render(&whole).is_ok(), "a whole JPEG is fine");
        for cut in [3_000, whole.len() / 2, whole.len() - 2] {
            assert_eq!(
                render(&whole[..cut]).err(),
                Some(PhotoError::Unreadable),
                "JPEG cut at {cut} of {}",
                whole.len()
            );
        }

        let whole_png = png(300, 200);
        assert_eq!(
            render(&whole_png[..whole_png.len() / 2]).err(),
            Some(PhotoError::Unreadable)
        );

        let mut webp = Vec::new();
        DynamicImage::ImageRgb8(RgbImage::from_pixel(300, 200, Rgb([1, 2, 3])))
            .write_to(&mut Cursor::new(&mut webp), ImageFormat::WebP)
            .unwrap();
        assert!(render(&webp).is_ok());
        assert_eq!(render(&webp[..webp.len() / 2]).err(), Some(PhotoError::Unreadable));
    }

    #[test]
    fn only_media_paths_map_to_the_disk() {
        assert_eq!(disk_path("media/stall/abc_640.jpg"), Some("stall/abc_640.jpg"));
        assert_eq!(disk_path("sellers/ktp/abc.jpg"), None);
        assert_eq!(disk_path("media/../private/sellers/ktp/a.jpg"), None);
    }
}
