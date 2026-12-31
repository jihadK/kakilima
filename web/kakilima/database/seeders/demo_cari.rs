//! Data uji **khusus dev/staging** untuk PLAN-03 Cari (§10, DB3-3, D3-07). Tidak dipanggil oleh
//! seeder `database`; dijalankan manual:
//!
//! - `laravel db:seed demo_cari`         → skenario tetap (± 11 lapak di Bandung, Jakarta, Makassar, Jayapura)
//! - `laravel db:seed demo_cari_volume`  → 10.000 lapak TERVERIFIKASI + ± 13.000 tempat mangkal di Bandung
//!   (uji kinerja U3-30)
//!
//! Ditolak bila `APP_ENV` bukan `local` / `testing` / `staging`. Semua nomor HP dummy memakai awalan
//! `+62800` (bukan awalan seluler yang terpakai) sehingga tidak pernah menyentuh nomor sungguhan;
//! menjalankan ulang tidak menggandakan data (akun per nomor, profil per akun, tempat hanya untuk
//! profil yang belum punya tempat). Skenario `LIVE` (sesi PLAN-02) menyusul di Tahap B.
use laravel::config::app::Environment;
use laravel::db::{self, seeder};

/// Awalan nomor skenario tetap dan data volume.
const SCENARIO_PHONE_PREFIX: &str = "+6280090000";
const VOLUME_PHONE_PREFIX: &str = "+628001";
const VOLUME_SELLERS: i32 = 10_000;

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
    // WITA (U3-22).
    Scenario {
        timezone: "Asia/Makassar",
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

    for scenario in SCENARIOS {
        seed_scenario(scenario).await?;
    }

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

    let (business_name, slug, seller_type, status, timezone, show_contact) = (
        scenario.business_name,
        scenario.category_slug,
        scenario.seller_type,
        scenario.verification_status,
        scenario.timezone,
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
                {timezone}, 'ADMIN', {show_contact}, {delivery_enabled}, {delivery_fee}::numeric,
                {delivery_radius}::numeric, {delivery_enabled}
         FROM tbm_categories k
         WHERE k.slug = {slug}
         ON CONFLICT (user_id) WHERE deleted_at IS NULL DO UPDATE SET
             business_name = EXCLUDED.business_name,
             category_id = EXCLUDED.category_id,
             seller_type = EXCLUDED.seller_type,
             verification_status = EXCLUDED.verification_status,
             timezone = EXCLUDED.timezone,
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

    Ok(())
}
