use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use laravel::config::Section;
use laravel::db::{self, seeder};
use laravel::numeric::Decimal;

/// Lokasi berkas sumber kode wilayah (lihat `database/seeders/README.md`).
#[derive(Clone, Debug, Section)]
pub struct AreaSeed {
    #[env("AREA_DATA_DIR", default = "storage/app/seed/wilayah")]
    pub data_dir: String,
}

const CODES_FILE: &str = "wilayah.sql";
const CENTROIDS_DIR: &str = "boundaries";
const CHUNK_SIZE: usize = 1_000;

/// Impor kode wilayah Kemendagri ke `tbm_areas` (D30, T-01-g), idempoten berdasar `code`.
///
/// Berkas sumber hanya dibaca sebagai data teks (baris `('kode','nama')`), tidak pernah
/// dijalankan sebagai SQL. Kode yang tidak ada lagi di sumber ditandai `is_active = false`.
#[seeder]
pub async fn areas() -> laravel::Result<()> {
    let dir = PathBuf::from(&laravel::config().section::<AreaSeed>().data_dir);

    let codes_path = dir.join(CODES_FILE);
    let source = tokio::fs::read_to_string(&codes_path).await.map_err(|error| {
        laravel::Error::msg(format!(
            "berkas {} tidak terbaca ({error}); unduh dulu sesuai database/seeders/README.md",
            codes_path.display()
        ))
    })?;

    let names = parse_codes(&source)?;
    let centroids = read_centroids(&dir.join(CENTROIDS_DIR)).await?;
    let rows = build_rows(&names, &centroids)?;

    for level in ["PROVINSI", "KABKOTA", "KECAMATAN", "KELURAHAN"] {
        let batch: Vec<&AreaRow> = rows.iter().filter(|row| row.level == level).collect();

        for chunk in batch.chunks(CHUNK_SIZE) {
            upsert(chunk).await?;
        }
    }

    let retired = db::query!(
        "UPDATE tbm_areas SET is_active = false, updated_at = now()
         WHERE is_active AND updated_at < now()"
    )
    .update()
    .await?;

    let with_coordinates = rows.iter().filter(|row| row.lat.is_some()).count();
    tracing::info!(
        areas = rows.len(),
        with_coordinates,
        retired,
        "kode wilayah Kemendagri diimpor"
    );

    Ok(())
}

#[derive(Debug, Clone, PartialEq)]
struct AreaRow {
    code: String,
    level: &'static str,
    parent_code: Option<String>,
    name: String,
    district_name: Option<String>,
    city_name: Option<String>,
    province_name: Option<String>,
    lat: Option<Decimal>,
    lng: Option<Decimal>,
    timezone: &'static str,
    search_text: String,
}

async fn upsert(rows: &[&AreaRow]) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO tbm_areas (
             code, level, parent_code, name, district_name, city_name, province_name,
             lat, lng, timezone, search_text
         ) VALUES {...rows(
             code, level, parent_code, name, district_name, city_name, province_name,
             lat, lng, timezone, search_text
         )}
         ON CONFLICT (code) DO UPDATE SET
             level = EXCLUDED.level,
             parent_code = EXCLUDED.parent_code,
             name = EXCLUDED.name,
             district_name = EXCLUDED.district_name,
             city_name = EXCLUDED.city_name,
             province_name = EXCLUDED.province_name,
             lat = COALESCE(EXCLUDED.lat, tbm_areas.lat),
             lng = COALESCE(EXCLUDED.lng, tbm_areas.lng),
             timezone = EXCLUDED.timezone,
             search_text = EXCLUDED.search_text,
             is_active = true,
             updated_at = now()"
    )
    .insert()
    .await?;

    Ok(())
}

/// Membaca pasangan kode → nama dari `wilayah.sql` (cahyadsn/wilayah).
fn parse_codes(source: &str) -> laravel::Result<BTreeMap<String, String>> {
    let mut names = BTreeMap::new();

    for line in source.lines() {
        let Some((code, name, rest)) = parse_tuple(line) else {
            continue;
        };

        if level_of(&code).is_none() || !(rest.starts_with(')')) {
            return Err(laravel::Error::msg(format!("baris kode wilayah tidak dikenal: {code}")));
        }

        names.insert(code, name);
    }

    if names.is_empty() {
        return Err(laravel::Error::msg(
            "tidak ada kode wilayah yang terbaca dari wilayah.sql",
        ));
    }

    Ok(names)
}

/// Membaca titik pusat (centroid) dari berkas `wilayah_boundaries_*.sql` bila foldernya ada.
async fn read_centroids(dir: &Path) -> laravel::Result<HashMap<String, (Decimal, Decimal)>> {
    let mut centroids = HashMap::new();

    let Ok(mut entries) = tokio::fs::read_dir(dir).await else {
        tracing::warn!("folder titik pusat tidak ada; lat/lng wilayah dibiarkan kosong");
        return Ok(centroids);
    };

    while let Some(entry) = entries.next_entry().await? {
        let path = entry.path();

        if path.extension().is_some_and(|ext| ext == "sql") {
            let source = tokio::fs::read_to_string(&path).await?;
            centroids.extend(parse_centroids(&source));
        }
    }

    Ok(centroids)
}

fn parse_centroids(source: &str) -> impl Iterator<Item = (String, (Decimal, Decimal))> + '_ {
    source.lines().filter_map(|line| {
        let (code, _, rest) = parse_tuple(line)?;
        let mut numbers = rest.strip_prefix(',')?.splitn(3, ',');
        let lat = coordinate(numbers.next()?, -12.0..=7.0)?;
        let lng = coordinate(numbers.next()?, 94.0..=142.0)?;

        level_of(&code)?;

        Some((code, (lat, lng)))
    })
}

/// Angka koordinat dalam batas wilayah Indonesia, dibulatkan ke 7 desimal (`numeric(10,7)`).
fn coordinate(text: &str, bounds: std::ops::RangeInclusive<f64>) -> Option<Decimal> {
    let text = text.trim();
    let value: f64 = text.parse().ok()?;

    if !bounds.contains(&value) {
        return None;
    }

    let decimal: Decimal = text.parse().ok()?;

    Some(decimal.round(7))
}

/// Mengurai awal tuple SQL `('kode','nama'` dan mengembalikan sisa baris setelah nama.
fn parse_tuple(line: &str) -> Option<(String, String, &str)> {
    let rest = line.trim_start().strip_prefix("('")?;
    let code_end = rest.find('\'')?;
    let code = &rest[..code_end];
    let mut rest = rest[code_end..].strip_prefix("','")?;

    let mut name = String::new();
    loop {
        let quote = rest.find('\'')?;
        name.push_str(&rest[..quote]);
        rest = &rest[quote + 1..];

        match rest.strip_prefix('\'') {
            Some(after) => {
                name.push('\'');
                rest = after;
            }
            None => break,
        }
    }

    let name = name.trim();
    if name.is_empty() || name.chars().count() > 100 {
        return None;
    }

    Some((code.to_owned(), name.to_owned(), rest))
}

fn level_of(code: &str) -> Option<&'static str> {
    let parts: Vec<&str> = code.split('.').collect();
    let widths: Vec<usize> = parts.iter().map(|part| part.len()).collect();

    if !parts.iter().all(|part| part.bytes().all(|b| b.is_ascii_digit())) {
        return None;
    }

    match widths.as_slice() {
        [2] => Some("PROVINSI"),
        [2, 2] => Some("KABKOTA"),
        [2, 2, 2] => Some("KECAMATAN"),
        [2, 2, 2, 4] => Some("KELURAHAN"),
        _ => None,
    }
}

fn build_rows(
    names: &BTreeMap<String, String>,
    centroids: &HashMap<String, (Decimal, Decimal)>,
) -> laravel::Result<Vec<AreaRow>> {
    names
        .iter()
        .map(|(code, name)| {
            let level = level_of(code).unwrap_or("KELURAHAN");
            let ancestor = |len: usize| (code.len() > len).then(|| names.get(&code[..len]).cloned()).flatten();
            let province_name = ancestor(2);
            let city_name = ancestor(5);
            let district_name = ancestor(8);
            let parent_code = code.rfind('.').map(|dot| code[..dot].to_owned());

            if let Some(parent) = &parent_code
                && !names.contains_key(parent)
            {
                return Err(laravel::Error::msg(format!("induk {parent} untuk {code} tidak ada")));
            }

            let (lat, lng) = centroids.get(code).cloned().unzip();
            let search_text = search_text(&[
                Some(name.as_str()),
                district_name.as_deref(),
                city_name.as_deref(),
                province_name.as_deref(),
            ]);

            Ok(AreaRow {
                code: code.clone(),
                level,
                parent_code,
                name: name.clone(),
                district_name,
                city_name,
                province_name,
                lat,
                lng,
                timezone: timezone_of(code)?,
                search_text,
            })
        })
        .collect()
}

/// Zona waktu dari kode provinsi (AT-15): WIB, WITA, atau WIT.
fn timezone_of(code: &str) -> laravel::Result<&'static str> {
    match &code[..2] {
        "11" | "12" | "13" | "14" | "15" | "16" | "17" | "18" | "19" | "21" | "31" | "32" | "33" | "34" | "35"
        | "36" | "61" | "62" => Ok("Asia/Jakarta"),
        "51" | "52" | "53" | "63" | "64" | "65" | "71" | "72" | "73" | "74" | "75" | "76" => Ok("Asia/Makassar"),
        "81" | "82" | "91" | "92" | "93" | "94" | "95" | "96" => Ok("Asia/Jayapura"),
        province => Err(laravel::Error::msg(format!("kode provinsi {province} tidak dikenal"))),
    }
}

/// Teks cari huruf kecil tanpa tanda baca. Nama sendiri di depan (tanpa awalan "Kabupaten"/"Kota")
/// agar pencarian prefiks `LIKE 'kata%'` cocok dengan nama daerah yang diketik.
fn search_text(parts: &[Option<&str>]) -> String {
    let mut words: Vec<String> = Vec::new();

    if let Some(Some(name)) = parts.first() {
        let short = name
            .strip_prefix("Kabupaten ")
            .or_else(|| name.strip_prefix("Kota "))
            .unwrap_or(name);
        words.push(normalize(short));
    }

    words.extend(parts.iter().flatten().map(|part| normalize(part)));

    words.retain(|word| !word.is_empty());
    words.join(" ")
}

fn normalize(text: &str) -> String {
    text.chars()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_reads_codes_and_escaped_names() {
        let source = "-- Provinsi\nINSERT INTO wilayah (kode, nama)\nVALUES\n('11','Aceh'),\n('11.01','Kabupaten Aceh Selatan'),\n('11.01.02','Kluet Utara'),\n('11.01.02.2018','Pasi Kuala Ba''u');";

        let names = parse_codes(source).unwrap();

        assert_eq!(names.len(), 4);
        assert_eq!(names["11.01.02.2018"], "Pasi Kuala Ba'u");
    }

    #[test]
    fn it_rejects_unknown_code_shapes() {
        assert!(parse_codes("('11.1','Salah'),").is_err());
    }

    #[test]
    fn it_reads_centroids_inside_indonesia_only() {
        let source = "\t('31.01.01','Kepulauan Seribu Utara',-5.580134480445578,106.55358267845662,'[[...]]'),\n\t('31.01.02','Di luar',45.0,106.5,'[]'),";

        let centroids: HashMap<_, _> = parse_centroids(source).collect();

        assert_eq!(centroids.len(), 1);
        assert_eq!(centroids["31.01.01"].0.to_string(), "-5.5801345");
    }

    #[test]
    fn it_builds_labels_parents_and_timezones() {
        let names: BTreeMap<String, String> = [
            ("32", "Jawa Barat"),
            ("32.73", "Kota Bandung"),
            ("32.73.11", "Sukajadi"),
            ("32.73.11.1001", "Sukawarna"),
        ]
        .into_iter()
        .map(|(code, name)| (code.to_owned(), name.to_owned()))
        .collect();

        let rows = build_rows(&names, &HashMap::new()).unwrap();
        let village = rows.iter().find(|row| row.code == "32.73.11.1001").unwrap();
        let city = rows.iter().find(|row| row.code == "32.73").unwrap();

        assert_eq!(village.level, "KELURAHAN");
        assert_eq!(village.parent_code.as_deref(), Some("32.73.11"));
        assert_eq!(village.district_name.as_deref(), Some("Sukajadi"));
        assert_eq!(village.city_name.as_deref(), Some("Kota Bandung"));
        assert_eq!(village.timezone, "Asia/Jakarta");
        assert_eq!(
            village.search_text,
            "sukawarna sukawarna sukajadi kota bandung jawa barat"
        );
        assert!(city.search_text.starts_with("bandung "));
    }

    #[test]
    fn it_maps_eastern_provinces_to_wit() {
        assert_eq!(timezone_of("96.71").unwrap(), "Asia/Jayapura");
        assert_eq!(timezone_of("73").unwrap(), "Asia/Makassar");
    }
}
