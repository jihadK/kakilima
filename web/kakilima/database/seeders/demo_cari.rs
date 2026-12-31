//! Data uji **khusus dev/staging** untuk PLAN-03 Cari (§10, DB3-3, D3-07) dan PLAN-02 Lapak (§10
//! DU2-1..3, DU2-5). Tidak dipanggil oleh seeder `database`; dijalankan manual:
//!
//! - `laravel db:seed demo_cari`         → skenario tetap (± 13 lapak di Bandung, Jakarta, Surabaya,
//!   Makassar, Jayapura) + katalog (DU2-1) + jadwal tempat (DU2-2, termasuk lintas tengah malam)
//! - `laravel db:seed demo_sesi`         → `demo_cari` + 5 lapak **sesi live** di Sukajadi (PLAN-03 §10:
//!   Keliling segar, Keliling 11 menit, Mangkal, Mangkal keluar radius 6 menit, Istirahat). Waktu
//!   relatif terhadap saat seeder dijalankan; jalankan ulang untuk menyegarkan
//! - `laravel db:seed demo_cari_volume`  → 10.000 lapak TERVERIFIKASI + ± 13.000 tempat mangkal di Bandung
//!   + 2.000 sesi live (uji kinerja U3-30, DB3-3, DU2-5)
//!
//! Ditolak bila `APP_ENV` bukan `local` / `testing` / `staging`. Semua nomor HP dummy memakai awalan
//! `+62800` (bukan awalan seluler yang terpakai) sehingga tidak pernah menyentuh nomor sungguhan;
//! menjalankan ulang tidak menggandakan data (akun per nomor, profil per akun, tempat hanya untuk
//! profil yang belum punya tempat, katalog hanya untuk profil yang belum punya produk, jadwal hanya
//! untuk tempat yang belum berjadwal, satu sesi aktif per lapak). Foto produk menunjuk path
//! `seed/demo/...` di disk publik tanpa berkas sungguhan.
//!
//! `demo_sesi` sengaja terpisah dari `demo_cari`: uji PLAN-03 Tahap A (`tests/api_browse.rs`)
//! memakai `demo_cari` dan menghitung lapak di sekitar Sukajadi.
use laravel::config::app::Environment;
use laravel::db::{self, seeder};

/// Awalan nomor skenario tetap dan data volume.
const SCENARIO_PHONE_PREFIX: &str = "+6280090000";
const VOLUME_PHONE_PREFIX: &str = "+628001";
const VOLUME_SELLERS: i32 = 10_000;
/// DB3-3 / DU2-5: lapak volume nomor 1..=2.000 sedang berjualan.
const VOLUME_LIVE_SELLERS: i32 = 2_000;
/// Admin pelaku "disembunyikan Admin" pada data uji. Nonaktif dan tanpa hash sandi yang sah,
/// jadi tidak pernah bisa masuk portal.
const DEMO_ADMIN_EMAIL: &str = "admin.data-uji@kakilima.invalid";

struct Spot {
    name: &'static str,
    lat: f64,
    lng: f64,
    landmark: Option<&'static str>,
    address: Option<&'static str>,
    custom_area_name: Option<&'static str>,
    /// Nama kelurahan resmi (dipakai bila tabel wilayah sudah diisi `db:seed areas`).
    official_area: Option<(&'static str, &'static str)>,
    is_primary: bool,
}

struct Scenario {
    suffix: &'static str,
    business_name: &'static str,
    category_slug: &'static str,
    seller_type: &'static str,
    verification_status: &'static str,
    timezone: &'static str,
    timezone_source: &'static str,
    show_contact: bool,
    delivery: Option<(i64, f64)>,
    account_deactivated: bool,
    spots: &'static [Spot],
}

const fn spot(name: &'static str, lat: f64, lng: f64) -> Spot {
    Spot {
        name,
        lat,
        lng,
        landmark: None,
        address: None,
        custom_area_name: None,
        official_area: None,
        is_primary: true,
    }
}

const fn seller(
    suffix: &'static str,
    business_name: &'static str,
    category_slug: &'static str,
    seller_type: &'static str,
    spots: &'static [Spot],
) -> Scenario {
    Scenario {
        suffix,
        business_name,
        category_slug,
        seller_type,
        verification_status: "TERVERIFIKASI",
        timezone: "Asia/Jakarta",
        timezone_source: "ADMIN",
        show_contact: true,
        delivery: None,
        account_deactivated: false,
        spots,
    }
}

/// §10 (bagian Tahap A). Pusat uji: Sukajadi, Bandung (-6.8899, 107.5938).
const SCENARIOS: &[Scenario] = &[
    seller(
        "01",
        "Bakso Pak Darto",
        "bakso-mie-ayam",
        "KELILING",
        &[Spot {
            landmark: Some("Sebelah warung Bu Ani"),
            address: Some("Jl. Sukajadi No. 12, Sukajadi, Kota Bandung"),
            official_area: Some(("Sukajadi", "Kota Bandung")),
            ..spot("Depan SDN 3", -6.8902000, 107.5930000)
        }],
    ),
    // OFFLINE dengan 2 tempat (U3-05) + teks bebas daerah (U3-24).
    seller(
        "02",
        "Sayur Bu Tini",
        "sayur",
        "MANGKAL",
        &[
            Spot {
                landmark: Some("Pintu utara pasar"),
                ..spot("Pasar Sederhana", -6.8950000, 107.5990000)
            },
            Spot {
                custom_area_name: Some("Kampung Cibogo"),
                is_primary: false,
                ..spot("Gang Mawar", -6.8870000, 107.5900000)
            },
        ],
    ),
    Scenario {
        show_contact: false,
        ..seller(
            "03",
            "Soto Mang Udin",
            "soto-sop",
            "KEDUANYA",
            &[spot("Taman Sukajadi", -6.8800000, 107.6050000)],
        )
    },
    // Melayani antar, radius 1 km.
    Scenario {
        delivery: Some((3000, 1.0)),
        ..seller(
            "04",
            "Es Kelapa Bu Nining",
            "es-minuman",
            "KELILING",
            &[spot("Depan Masjid Al-Ikhlas", -6.9000000, 107.6000000)],
        )
    },
    // OFFLINE tanpa tempat (U3-06).
    seller("05", "Martabak Bang Jago", "martabak", "MANGKAL", &[]),
    Scenario {
        verification_status: "NONAKTIF",
        ..seller(
            "06",
            "Nasi Goreng Pak Kumis",
            "nasi-goreng",
            "MANGKAL",
            &[spot("Simpang Lima Sukajadi", -6.8905000, 107.5945000)],
        )
    },
    Scenario {
        verification_status: "MENUNGGU_VERIFIKASI",
        ..seller(
            "07",
            "Seblak Teh Rina",
            "seblak",
            "KELILING",
            &[spot("Depan Kampus", -6.8910000, 107.5920000)],
        )
    },
    Scenario {
        account_deactivated: true,
        ..seller(
            "08",
            "Bakso Granat Bu Ida",
            "bakso-mie-ayam",
            "MANGKAL",
            &[spot("Depan Apotek", -6.8890000, 107.5940000)],
        )
    },
    // WITA (U3-22); zona dari posisi pertama, belum dikoreksi Admin (DU2-3, AT2-33).
    Scenario {
        timezone: "Asia/Makassar",
        timezone_source: "OTOMATIS",
        ..seller(
            "09",
            "Coto Daeng Sitti",
            "soto-sop",
            "MANGKAL",
            &[spot("Pantai Losari", -5.1477000, 119.4327000)],
        )
    },
    Scenario {
        timezone: "Asia/Jayapura",
        ..seller(
            "10",
            "Papeda Mama Yosina",
            "lainnya",
            "MANGKAL",
            &[spot("Pasar Hamadi", -2.5640000, 140.7110000)],
        )
    },
    seller(
        "11",
        "Kopi Keliling Mas Bayu",
        "kopi",
        "KELILING",
        &[spot("Taman Monas", -6.1754000, 106.8272000)],
    ),
    // PLAN-02 DU2-2: 10 tempat aktif (batas KPT-139). Surabaya, jauh dari area uji Sukajadi.
    seller(
        "12",
        "Cilok Kang Asep",
        "lainnya",
        "KEDUANYA",
        &[
            spot("Tugu Pahlawan", -7.2458000, 112.7378000),
            Spot {
                is_primary: false,
                ..spot("Taman Bungkul", -7.2911000, 112.7398000)
            },
            Spot {
                is_primary: false,
                ..spot("Depan Balai Kota", -7.2593000, 112.7470000)
            },
            Spot {
                is_primary: false,
                ..spot("Jembatan Merah", -7.2369000, 112.7378000)
            },
            Spot {
                is_primary: false,
                ..spot("Kya-Kya Kembang Jepun", -7.2389000, 112.7410000)
            },
            Spot {
                is_primary: false,
                ..spot("Pasar Genteng", -7.2620000, 112.7440000)
            },
            Spot {
                is_primary: false,
                ..spot("Taman Apsari", -7.2639000, 112.7425000)
            },
            Spot {
                is_primary: false,
                ..spot("Depan Stasiun Gubeng", -7.2652000, 112.7520000)
            },
            Spot {
                is_primary: false,
                ..spot("Kampus Unair B", -7.2722000, 112.7580000)
            },
            Spot {
                is_primary: false,
                ..spot("Taman Prestasi", -7.2640000, 112.7440000)
            },
        ],
    ),
    // PLAN-02 DU2-1: 200 produk (batas AT2-03), diisi `seed_full_catalog`.
    seller(
        "13",
        "Kelontong Keliling Cak Mat",
        "lainnya",
        "KELILING",
        &[spot("Pasar Atom", -7.2400000, 112.7460000)],
    ),
];

struct Product {
    name: &'static str,
    price: i64,
    unit: Option<&'static str>,
    available: bool,
    /// KPT-136: produk boleh tanpa foto.
    photos: i16,
    /// `Some(n)` = hitung stok nyala (AT2-06).
    stock: Option<i32>,
    /// Kode alasan `PRODUK_SEMBUNYI` (AT2-08).
    hidden: Option<&'static str>,
}

const fn product(name: &'static str, price: i64, unit: Option<&'static str>) -> Product {
    Product {
        name,
        price,
        unit,
        available: true,
        photos: 1,
        stock: None,
        hidden: None,
    }
}

/// DU2-1: 3 lapak TERVERIFIKASI, 12 produk (2 Habis, 1 tanpa foto, 1 disembunyikan Admin,
/// 1 hitung stok = 0, 1 dengan 3 foto).
const CATALOGS: &[(&str, &[Product])] = &[
    (
        "01",
        &[
            Product {
                photos: 3,
                ..product("Bakso Urat", 15000, Some("mangkuk"))
            },
            product("Mie Ayam Bakso", 18000, Some("mangkuk")),
            Product {
                available: false,
                ..product("Bakso Telur", 20000, Some("mangkuk"))
            },
            Product {
                photos: 0,
                ..product("Es Teh Manis", 4000, Some("gelas"))
            },
        ],
    ),
    (
        "02",
        &[
            product("Bayam", 3000, Some("ikat")),
            Product {
                available: false,
                ..product("Kangkung", 3000, Some("ikat"))
            },
            Product {
                available: false,
                stock: Some(0),
                ..product("Tahu Putih", 5000, Some("bungkus"))
            },
            Product {
                hidden: Some("HARGA_TIDAK_WAJAR"),
                ..product("Cabai Rawit", 95000, Some("ons"))
            },
        ],
    ),
    (
        "03",
        &[
            product("Soto Ayam", 15000, Some("porsi")),
            product("Sop Iga", 30000, Some("porsi")),
            Product {
                stock: Some(12),
                ..product("Sate Usus", 2000, Some("tusuk"))
            },
            product("Nasi Putih", 5000, Some("piring")),
        ],
    ),
];

/// (lapak, nama tempat, hari ISO, mulai, selesai) — jam setempat lapak (BR-WKT-02).
type ScheduleRow = (&'static str, &'static str, i16, &'static str, &'static str);

/// DU2-2: lapak A (Sayur Bu Tini) 2 tempat berjadwal, termasuk Sabtu 18.00–02.00 lintas tengah
/// malam (KPT-142); jadwal WITA untuk label zona (U3-22).
const SCHEDULES: &[ScheduleRow] = &[
    ("02", "Pasar Sederhana", 1, "06:00", "10:00"),
    ("02", "Pasar Sederhana", 2, "06:00", "10:00"),
    ("02", "Pasar Sederhana", 3, "06:00", "10:00"),
    ("02", "Pasar Sederhana", 4, "06:00", "10:00"),
    ("02", "Pasar Sederhana", 5, "06:00", "10:00"),
    ("02", "Gang Mawar", 6, "18:00", "02:00"),
    ("09", "Pantai Losari", 1, "07:00", "11:00"),
    ("09", "Pantai Losari", 3, "07:00", "11:00"),
    ("09", "Pantai Losari", 5, "07:00", "11:00"),
];

struct Live {
    suffix: &'static str,
    selling_status: &'static str,
    /// `None` = Keliling di `position`; `Some(nama)` = Mangkal di tempat tersimpan itu.
    spot: Option<&'static str>,
    position: (f64, f64),
    location_ago_s: i32,
    left_spot_ago_s: Option<i32>,
    delivery_now: bool,
}

/// PLAN-03 §10 skenario live (dipakai `demo_sesi`). Pusat uji Sukajadi (-6.8899, 107.5938).
const LIVE_SELLERS: &[Scenario] = &[
    Scenario {
        delivery: Some((2000, 2.0)),
        ..seller("14", "Siomay Mang Ujang", "lainnya", "KELILING", &[])
    },
    seller("15", "Cuanki Kang Dedi", "bakso-mie-ayam", "KELILING", &[]),
    seller(
        "16",
        "Gorengan Bu Euis",
        "lainnya",
        "MANGKAL",
        &[spot("Depan Minimarket Sukajadi", -6.8885000, 107.5925000)],
    ),
    seller(
        "17",
        "Bubur Ayam Pak Haji",
        "lainnya",
        "MANGKAL",
        &[spot("Pertigaan Cipedes", -6.8860000, 107.5970000)],
    ),
    seller("18", "Es Cendol Mang Oyo", "es-minuman", "KELILING", &[]),
];

const LIVE: &[Live] = &[
    Live {
        suffix: "14",
        selling_status: "BERJUALAN",
        spot: None,
        position: (-6.8880000, 107.5960000),
        location_ago_s: 20,
        left_spot_ago_s: None,
        delivery_now: true,
    },
    // Lebih lama dari `lokasi.sembunyi_menit` (10) → tidak tampil (BR-LOK-02).
    Live {
        suffix: "15",
        selling_status: "BERJUALAN",
        spot: None,
        position: (-6.8920000, 107.5900000),
        location_ago_s: 11 * 60,
        left_spot_ago_s: None,
        delivery_now: false,
    },
    Live {
        suffix: "16",
        selling_status: "BERJUALAN",
        spot: Some("Depan Minimarket Sukajadi"),
        position: (-6.8885000, 107.5925000),
        location_ago_s: 30 * 60,
        left_spot_ago_s: None,
        delivery_now: false,
    },
    // Keluar radius 6 menit tanpa jawaban (> `lokasi.pindah_sembunyi_menit` 5).
    Live {
        suffix: "17",
        selling_status: "BERJUALAN",
        spot: Some("Pertigaan Cipedes"),
        position: (-6.8860000, 107.5970000),
        location_ago_s: 40 * 60,
        left_spot_ago_s: Some(6 * 60),
        delivery_now: false,
    },
    Live {
        suffix: "18",
        selling_status: "ISTIRAHAT",
        spot: None,
        position: (-6.8930000, 107.5950000),
        location_ago_s: 60,
        left_spot_ago_s: None,
        delivery_now: false,
    },
];

const LIVE_CATALOGS: &[(&str, &[Product])] = &[
    ("14", &[product("Siomay Komplit", 15000, Some("porsi"))]),
    ("15", &[product("Cuanki Lidah", 12000, Some("mangkuk"))]),
    (
        "16",
        &[
            product("Bala-bala", 1000, Some("buah")),
            product("Tahu Isi", 1000, Some("buah")),
        ],
    ),
    ("17", &[product("Bubur Ayam Spesial", 17000, Some("mangkuk"))]),
    ("18", &[product("Es Cendol", 8000, Some("gelas"))]),
];

fn ensure_not_production() -> laravel::Result<()> {
    match laravel::config().app.env {
        Environment::Local | Environment::Testing | Environment::Staging => Ok(()),
        ref other => Err(laravel::Error::msg(format!(
            "seeder data uji hanya untuk dev/staging (APP_ENV={})",
            other.as_str()
        ))),
    }
}

#[seeder]
pub async fn demo_cari() -> laravel::Result<()> {
    ensure_not_production()?;
    super::categories().await?;
    super::reason_options().await?;

    for scenario in SCENARIOS {
        seed_scenario(scenario).await?;
    }
    for (suffix, products) in CATALOGS {
        seed_catalog(suffix, products).await?;
    }
    seed_full_catalog("13").await?;
    seed_schedules(SCHEDULES).await?;

    Ok(())
}

/// PLAN-03 §10 skenario live (Tahap B) di atas `demo_cari`. Sesi aktif dipakai ulang; posisi &
/// waktu disegarkan relatif terhadap sekarang setiap kali dijalankan.
#[seeder]
pub async fn demo_sesi() -> laravel::Result<()> {
    demo_cari().await?;

    for scenario in LIVE_SELLERS {
        seed_scenario(scenario).await?;
    }
    for (suffix, products) in LIVE_CATALOGS {
        seed_catalog(suffix, products).await?;
    }
    for live in LIVE {
        seed_live(live).await?;
    }

    Ok(())
}

async fn profile_id(suffix: &str) -> laravel::Result<(i64, i64)> {
    let phone = format!("{SCENARIO_PHONE_PREFIX}{suffix}");
    let row = db::query!(
        "SELECT p.id, p.user_id FROM tbm_seller_profiles p JOIN tbm_users u ON u.id = p.user_id
         WHERE u.phone = {phone} AND u.deleted_at IS NULL AND p.deleted_at IS NULL"
    )
    .select_one_as::<(i64, i64)>()
    .await?;
    row.ok_or_else(|| laravel::Error::msg(format!("lapak uji {suffix} belum ada")))
}

async fn demo_admin_id() -> laravel::Result<i64> {
    let email = DEMO_ADMIN_EMAIL;
    db::query!(
        "INSERT INTO tbm_admins (name, email, password, role, is_active, must_change_password)
         VALUES ('Admin Data Uji', {email}, '!', 'ADMIN', false, true)
         ON CONFLICT (email) DO UPDATE SET is_active = false
         RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .ok_or_else(|| laravel::Error::msg("admin data uji tidak terbuat"))
}

/// Katalog hanya untuk lapak yang belum punya produk sama sekali (termasuk yang dihapus lunak).
async fn seed_catalog(suffix: &str, products: &[Product]) -> laravel::Result<()> {
    let (profile_id, _) = profile_id(suffix).await?;
    if has_products(profile_id).await? {
        return Ok(());
    }

    for (index, item) in products.iter().enumerate() {
        let sort_order = i32::try_from(index).unwrap_or(i32::MAX);
        let (name, price, unit, available, stock) = (item.name, item.price, item.unit, item.available, item.stock);
        let track_stock = stock.is_some();
        let hidden = item.hidden;
        let admin_id = match hidden {
            Some(_) => Some(demo_admin_id().await?),
            None => None,
        };
        let product_id = db::query!(
            "INSERT INTO tbm_products (
                 seller_profile_id, name, price, unit, is_available, sort_order, track_stock, stock_qty,
                 hidden_by_admin_at, hidden_by_admin_id, hidden_reason_code, hidden_note
             )
             VALUES (
                 {profile_id}, {name}, {price}::numeric, {unit}, {available}, {sort_order}, {track_stock},
                 {stock}::int, CASE WHEN {hidden}::text IS NOT NULL THEN now() END, {admin_id}::bigint,
                 {hidden}::text, CASE WHEN {hidden}::text IS NOT NULL THEN 'Data uji' END
             )
             RETURNING id"
        )
        .scalar::<i64>()
        .await?
        .ok_or_else(|| laravel::Error::msg("produk uji tidak terbuat"))?;

        for photo in 0..item.photos {
            let path = format!("seed/demo/products/{suffix}-{index}-{photo}.jpg");
            let thumb = format!("seed/demo/products/{suffix}-{index}-{photo}-thumb.jpg");
            db::query!(
                "INSERT INTO tbm_product_photos (product_id, path, thumb_path, sort_order)
                 VALUES ({product_id}, {path}, {thumb}, {photo})"
            )
            .insert()
            .await?;
        }
    }

    Ok(())
}

async fn has_products(profile_id: i64) -> laravel::Result<bool> {
    Ok(
        db::query!("SELECT 1 FROM tbm_products WHERE seller_profile_id = {profile_id} LIMIT 1")
            .scalar::<i32>()
            .await?
            .is_some(),
    )
}

/// DU2-1: lapak dengan 200 produk aktif (batas AT2-03), tanpa foto; tiap 10 produk satu Habis.
async fn seed_full_catalog(suffix: &str) -> laravel::Result<()> {
    let (profile_id, _) = profile_id(suffix).await?;
    if has_products(profile_id).await? {
        return Ok(());
    }

    db::query!(
        "INSERT INTO tbm_products (seller_profile_id, name, price, unit, is_available, sort_order)
         SELECT {profile_id}, 'Barang Uji ' || lpad(i::text, 3, '0'), (1000 + i * 100)::numeric, 'buah',
                i % 10 <> 0, i
         FROM generate_series(1, 200) AS i"
    )
    .insert()
    .await?;

    Ok(())
}

/// Jadwal hanya untuk tempat (aktif) yang belum berjadwal.
async fn seed_schedules(rows: &[ScheduleRow]) -> laravel::Result<()> {
    let mut seeded: Vec<(&str, &str)> = Vec::new();
    for &(suffix, spot_name, day, start, end) in rows {
        let (profile_id, _) = profile_id(suffix).await?;
        let spot_id = db::query!(
            "SELECT id FROM tbm_seller_spots
             WHERE seller_profile_id = {profile_id} AND name = {spot_name} AND deleted_at IS NULL
             ORDER BY id LIMIT 1"
        )
        .scalar::<i64>()
        .await?
        .ok_or_else(|| laravel::Error::msg(format!("tempat uji {spot_name} belum ada")))?;

        if !seeded.contains(&(suffix, spot_name)) {
            let scheduled =
                db::query!("SELECT 1 FROM tbm_seller_spot_schedules WHERE seller_spot_id = {spot_id} LIMIT 1")
                    .scalar::<i32>()
                    .await?
                    .is_some();
            if scheduled {
                continue;
            }
            seeded.push((suffix, spot_name));
        }

        db::query!(
            "INSERT INTO tbm_seller_spot_schedules (seller_spot_id, day_of_week, start_time, end_time)
             VALUES ({spot_id}, {day}, {start}::time, {end}::time)"
        )
        .insert()
        .await?;
    }

    Ok(())
}

/// Satu sesi aktif + posisi live; `selling_status` diubah bersama (C3-02). `auto_end_at`
/// mengikuti AT2-52 (Keliling: posisi + 60 menit) / AT2-54 (Mangkal tanpa jadwal: + 12 jam).
async fn seed_live(live: &Live) -> laravel::Result<()> {
    let (profile_id, user_id) = profile_id(live.suffix).await?;
    let (lat, lng) = live.position;
    let mode = if live.spot.is_some() { "MANGKAL" } else { "KELILING" };
    let spot_name = live.spot;
    let spot_id = match spot_name {
        Some(name) => Some(
            db::query!(
                "SELECT id FROM tbm_seller_spots
                 WHERE seller_profile_id = {profile_id} AND name = {name} AND deleted_at IS NULL
                 ORDER BY id LIMIT 1"
            )
            .scalar::<i64>()
            .await?
            .ok_or_else(|| laravel::Error::msg(format!("tempat uji {name} belum ada")))?,
        ),
        None => None,
    };
    let (status, location_ago, left_ago, delivery_now) = (
        live.selling_status,
        live.location_ago_s,
        live.left_spot_ago_s,
        live.delivery_now,
    );

    db::query!(
        "UPDATE tbm_seller_profiles
         SET selling_status = {status}, delivery_available_now = {delivery_now} AND delivery_enabled,
             updated_at = now()
         WHERE id = {profile_id}"
    )
    .statement()
    .await?;

    let existing =
        db::query!("SELECT id FROM tbr_selling_sessions WHERE seller_profile_id = {profile_id} AND ended_at IS NULL")
            .scalar::<i64>()
            .await?;
    let session_id = match existing {
        Some(id) => id,
        None => {
            let id = db::query!(
                "INSERT INTO tbr_selling_sessions (seller_profile_id, started_at, start_lat, start_lng, start_mode, timezone)
                 SELECT {profile_id}, now() - interval '1 hour', {lat}::numeric, {lng}::numeric, {mode}, timezone
                 FROM tbm_seller_profiles WHERE id = {profile_id}
                 RETURNING id"
            )
            .scalar::<i64>()
            .await?
            .ok_or_else(|| laravel::Error::msg("sesi uji tidak terbuat"))?;
            db::query!(
                "INSERT INTO tbh_selling_session_events
                     (session_id, seller_profile_id, kind, to_value, spot_id, lat, lng, actor_type, actor_id, created_at)
                 VALUES ({id}, {profile_id}, 'MULAI', {mode}, {spot_id}::bigint, {lat}::numeric, {lng}::numeric,
                         'PEDAGANG', {user_id}, now() - interval '1 hour')"
            )
            .insert()
            .await?;
            id
        }
    };

    db::query!(
        "INSERT INTO tbr_seller_live_positions (
             seller_profile_id, session_id, selling_mode, lat, lng, accuracy_m, location_at,
             current_spot_id, left_spot_at, auto_end_at, last_device
         )
         VALUES (
             {profile_id}, {session_id}, {mode}, {lat}::numeric, {lng}::numeric, 12,
             now() - make_interval(secs => {location_ago}::int), {spot_id}::bigint,
             now() - make_interval(secs => {left_ago}::int),
             CASE WHEN {mode}::text = 'KELILING'
                  THEN now() - make_interval(secs => {location_ago}::int) + interval '60 minutes'
                  ELSE now() - make_interval(secs => {location_ago}::int) + interval '12 hours' END,
             'seed-demo'
         )
         ON CONFLICT (seller_profile_id) DO UPDATE SET
             selling_mode = EXCLUDED.selling_mode,
             lat = EXCLUDED.lat,
             lng = EXCLUDED.lng,
             accuracy_m = EXCLUDED.accuracy_m,
             location_at = EXCLUDED.location_at,
             current_spot_id = EXCLUDED.current_spot_id,
             left_spot_at = EXCLUDED.left_spot_at,
             auto_end_at = EXCLUDED.auto_end_at,
             reminded_at = NULL,
             updated_at = now()"
    )
    .insert()
    .await?;

    Ok(())
}

async fn seed_scenario(scenario: &Scenario) -> laravel::Result<()> {
    let phone = format!("{SCENARIO_PHONE_PREFIX}{}", scenario.suffix);
    let name = format!("Uji {}", scenario.business_name);
    let deactivated = scenario.account_deactivated;
    let user_id = db::query!(
        "INSERT INTO tbm_users (phone, name, phone_verified_at, deactivated_at)
         VALUES ({phone}, {name}, now(), CASE WHEN {deactivated}::boolean THEN now() END)
         ON CONFLICT (phone) WHERE deleted_at IS NULL
         DO UPDATE SET deactivated_at = EXCLUDED.deactivated_at, updated_at = now()
         RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .ok_or_else(|| laravel::Error::msg("akun uji tidak terbuat"))?;

    let (business_name, slug, seller_type, status, timezone, timezone_source, show_contact) = (
        scenario.business_name,
        scenario.category_slug,
        scenario.seller_type,
        scenario.verification_status,
        scenario.timezone,
        scenario.timezone_source,
        scenario.show_contact,
    );
    let channel = if status == "MENUNGGU_VERIFIKASI" {
        "MANDIRI"
    } else {
        "ADMIN"
    };
    let (delivery_enabled, delivery_fee, delivery_radius) = match scenario.delivery {
        Some((fee, radius)) => (true, fee, Some(radius)),
        None => (false, 0, None),
    };

    let profile_id = db::query!(
        "INSERT INTO tbm_seller_profiles (
             user_id, business_name, category_id, seller_type, stall_photo_path, ktp_photo_path,
             registration_channel, verification_status, submitted_at, verified_at, timezone,
             timezone_source, show_contact, delivery_enabled, delivery_fee, delivery_radius_km,
             delivery_available_now
         )
         SELECT {user_id}, {business_name}, k.id, {seller_type}, 'seed/demo/stall.jpg',
                CASE WHEN {channel}::text = 'MANDIRI' THEN 'seed/demo/ktp.jpg' END,
                {channel}, {status}, now(),
                CASE WHEN {status}::text = 'TERVERIFIKASI' THEN now() END,
                {timezone}, {timezone_source}, {show_contact}, {delivery_enabled}, {delivery_fee}::numeric,
                {delivery_radius}::numeric, {delivery_enabled}
         FROM tbm_categories k
         WHERE k.slug = {slug}
         ON CONFLICT (user_id) WHERE deleted_at IS NULL DO UPDATE SET
             business_name = EXCLUDED.business_name,
             category_id = EXCLUDED.category_id,
             seller_type = EXCLUDED.seller_type,
             verification_status = EXCLUDED.verification_status,
             timezone = EXCLUDED.timezone,
             timezone_source = EXCLUDED.timezone_source,
             show_contact = EXCLUDED.show_contact,
             delivery_enabled = EXCLUDED.delivery_enabled,
             delivery_fee = EXCLUDED.delivery_fee,
             delivery_radius_km = EXCLUDED.delivery_radius_km,
             updated_at = now()
         RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .ok_or_else(|| laravel::Error::msg(format!("kategori {slug} belum ada")))?;

    let has_spots = db::query!("SELECT 1 FROM tbm_seller_spots WHERE seller_profile_id = {profile_id} LIMIT 1")
        .scalar::<i32>()
        .await?
        .is_some();
    if has_spots {
        return Ok(());
    }

    for spot in scenario.spots {
        let (name, lat, lng, landmark, address, custom, primary) = (
            spot.name,
            spot.lat,
            spot.lng,
            spot.landmark,
            spot.address,
            spot.custom_area_name,
            spot.is_primary,
        );
        let (area_name, city) = spot.official_area.unzip();
        db::query!(
            "INSERT INTO tbm_seller_spots (
                 seller_profile_id, name, address, landmark, lat, lng, area_code, custom_area_name,
                 is_primary, source
             )
             VALUES (
                 {profile_id}, {name}, {address}, {landmark}, {lat}::numeric, {lng}::numeric,
                 (SELECT code FROM tbm_areas
                  WHERE level = 'KELURAHAN' AND name = {area_name}::text AND city_name = {city}::text
                  ORDER BY code LIMIT 1),
                 {custom}, {primary}, 'ADMIN'
             )"
        )
        .insert()
        .await?;
    }

    Ok(())
}

/// DB3-3: 10.000 lapak TERVERIFIKASI tersebar di ± 13 × 16 km Kota Bandung; 30% punya tempat kedua.
/// Posisi diturunkan dari nomor urut (deterministik), bukan acak.
#[seeder]
pub async fn demo_cari_volume() -> laravel::Result<()> {
    ensure_not_production()?;
    super::categories().await?;

    let (prefix, count) = (VOLUME_PHONE_PREFIX, VOLUME_SELLERS);
    db::query!(
        "INSERT INTO tbm_users (phone, name, phone_verified_at)
         SELECT {prefix}::text || lpad(i::text, 7, '0'), 'Uji Volume ' || i, now()
         FROM generate_series(1, {count}::int) AS i
         ON CONFLICT (phone) WHERE deleted_at IS NULL DO NOTHING"
    )
    .insert()
    .await?;

    let like = format!("{VOLUME_PHONE_PREFIX}%");
    db::query!(
        "WITH cats AS (SELECT array_agg(id ORDER BY sort_order, id) AS ids FROM tbm_categories),
              words AS (SELECT ARRAY['Bakso', 'Sate', 'Nasi Goreng', 'Soto', 'Bubur', 'Siomay', 'Gorengan',
                                     'Martabak', 'Roti', 'Seblak', 'Rujak', 'Es Teh', 'Kopi', 'Jamu', 'Sayur',
                                     'Ikan', 'Buah', 'Cilok', 'Batagor', 'Mie Ayam'] AS w)
         INSERT INTO tbm_seller_profiles (
             user_id, business_name, category_id, seller_type, stall_photo_path,
             registration_channel, verification_status, verified_at, timezone, timezone_source
         )
         SELECT u.id,
                w[1 + (n % 20)] || ' Uji ' || n,
                ids[1 + (n % array_length(ids, 1))],
                (ARRAY['KELILING', 'MANGKAL', 'KEDUANYA'])[1 + (n % 3)],
                'seed/demo/stall.jpg', 'ADMIN', 'TERVERIFIKASI', now(), 'Asia/Jakarta', 'ADMIN'
         FROM (SELECT id, substr(phone, 8)::int AS n FROM tbm_users
               WHERE phone LIKE {like}::text AND deleted_at IS NULL) u
         CROSS JOIN cats CROSS JOIN words
         WHERE NOT EXISTS (
             SELECT 1 FROM tbm_seller_profiles p WHERE p.user_id = u.id AND p.deleted_at IS NULL
         )"
    )
    .insert()
    .await?;

    db::query!(
        "WITH sellers AS (
             SELECT p.id, substr(u.phone, 8)::int AS n
             FROM tbm_seller_profiles p
             JOIN tbm_users u ON u.id = p.user_id
             WHERE u.phone LIKE {like}::text
               AND NOT EXISTS (SELECT 1 FROM tbm_seller_spots s WHERE s.seller_profile_id = p.id)
         ),
         wanted AS (
             SELECT id, n, 1 AS k FROM sellers
             UNION ALL
             SELECT id, n, 2 FROM sellers WHERE n % 10 < 3
         )
         INSERT INTO tbm_seller_spots (seller_profile_id, name, lat, lng, is_primary, source)
         SELECT id,
                'Tempat Uji ' || n || '-' || k,
                round((-6.97 + 0.12 * ((hashtext(n || ':lat:' || k) & 2147483647) % 100000) / 100000.0)::numeric, 7),
                round((107.55 + 0.15 * ((hashtext(n || ':lng:' || k) & 2147483647) % 100000) / 100000.0)::numeric, 7),
                k = 1,
                'ADMIN'
         FROM wanted"
    )
    .insert()
    .await?;

    seed_volume_live(&like).await
}

/// DB3-3 / DU2-5: lapak volume nomor genap ≤ 2.000 Mangkal di tempat utamanya, ganjil Keliling di
/// titik acak (deterministik) dalam kotak Bandung; posisi 0–9 menit lalu. Sesi aktif dipakai
/// ulang, posisinya disegarkan.
async fn seed_volume_live(like: &str) -> laravel::Result<()> {
    let live = VOLUME_LIVE_SELLERS;
    db::query!(
        "WITH sellers AS (
             SELECT p.id, substr(u.phone, 8)::int AS n,
                    (SELECT s.id FROM tbm_seller_spots s
                     WHERE s.seller_profile_id = p.id AND s.is_primary AND s.deleted_at IS NULL) AS spot_id
             FROM tbm_seller_profiles p
             JOIN tbm_users u ON u.id = p.user_id
             WHERE u.phone LIKE {like}::text AND p.deleted_at IS NULL
               AND substr(u.phone, 8)::int <= {live}::int
         )
         INSERT INTO tbr_selling_sessions (seller_profile_id, started_at, start_mode, timezone)
         SELECT id, now() - interval '1 hour',
                CASE WHEN n % 2 = 0 AND spot_id IS NOT NULL THEN 'MANGKAL' ELSE 'KELILING' END, 'Asia/Jakarta'
         FROM sellers
         WHERE NOT EXISTS (
             SELECT 1 FROM tbr_selling_sessions t WHERE t.seller_profile_id = sellers.id AND t.ended_at IS NULL
         )"
    )
    .insert()
    .await?;

    db::query!(
        "WITH live AS (
             SELECT t.id AS session_id, t.seller_profile_id, t.start_mode, substr(u.phone, 8)::int AS n,
                    s.id AS spot_id, s.lat AS spot_lat, s.lng AS spot_lng
             FROM tbr_selling_sessions t
             JOIN tbm_seller_profiles p ON p.id = t.seller_profile_id
             JOIN tbm_users u ON u.id = p.user_id
             LEFT JOIN tbm_seller_spots s
                    ON s.seller_profile_id = p.id AND s.is_primary AND s.deleted_at IS NULL
                   AND t.start_mode = 'MANGKAL'
             WHERE u.phone LIKE {like}::text AND t.ended_at IS NULL
         )
         INSERT INTO tbr_seller_live_positions (
             seller_profile_id, session_id, selling_mode, lat, lng, accuracy_m, location_at,
             current_spot_id, auto_end_at, last_device
         )
         SELECT seller_profile_id, session_id, start_mode,
                coalesce(spot_lat, round((-6.97 + 0.12 * ((hashtext(n || ':live-lat') & 2147483647) % 100000)
                                          / 100000.0)::numeric, 7)),
                coalesce(spot_lng, round((107.55 + 0.15 * ((hashtext(n || ':live-lng') & 2147483647) % 100000)
                                          / 100000.0)::numeric, 7)),
                15, now() - make_interval(mins => n % 10), spot_id,
                now() - make_interval(mins => n % 10)
                    + CASE WHEN start_mode = 'MANGKAL' THEN interval '12 hours' ELSE interval '60 minutes' END,
                'seed-volume'
         FROM live
         ON CONFLICT (seller_profile_id) DO UPDATE SET
             location_at = EXCLUDED.location_at,
             auto_end_at = EXCLUDED.auto_end_at,
             left_spot_at = NULL,
             reminded_at = NULL,
             updated_at = now()"
    )
    .insert()
    .await?;

    db::query!(
        "UPDATE tbm_seller_profiles p SET selling_status = 'BERJUALAN', updated_at = now()
         FROM tbr_seller_live_positions l
         WHERE l.seller_profile_id = p.id AND l.last_device = 'seed-volume' AND p.selling_status = 'OFFLINE'"
    )
    .statement()
    .await?;

    Ok(())
}
