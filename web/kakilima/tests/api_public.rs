//! Public endpoints for guests (PLAN-01 §7.1a): E09 categories, E10 app config, E19 areas, and
//! the guest browsing rate limit (§5.4, D-26), version gate (D-21) and `X-App-Id` checks.

mod support;

use laravel::db;
use laravel::testing::prelude::*;

const INSTALL: &str = "3f2504e0-4f89-41d3-9a0c-0305e82c3301";

/// A request as the buyer app's interceptor sends it.
macro_rules! from_app {
    ($request:expr) => {
        $request
            .header("accept", "application/json")
            .header("x-app-id", "CUSTOMER")
            .header("x-app-version", "1.0.0")
            .header("x-app-platform", "android")
            .header("x-timezone", "Asia/Makassar")
            .header("x-install-id", INSTALL)
    };
}

async fn areas() -> laravel::Result<()> {
    db::query!(
        "INSERT INTO tbm_areas (code, level, parent_code, name, district_name, city_name, province_name, lat, lng, timezone, search_text) VALUES
         ('32', 'PROVINSI', NULL, 'Jawa Barat', NULL, NULL, NULL, -6.9, 107.6, 'Asia/Jakarta', 'jawa barat jawa barat'),
         ('32.73', 'KABKOTA', '32', 'Kota Bandung', NULL, NULL, 'Jawa Barat', -6.91, 107.61, 'Asia/Jakarta', 'bandung kota bandung jawa barat'),
         ('32.73.07', 'KECAMATAN', '32.73', 'Sukajadi', NULL, 'Kota Bandung', 'Jawa Barat', -6.8883309, 107.5900203, 'Asia/Jakarta', 'sukajadi sukajadi kota bandung jawa barat'),
         ('32.73.07.1001', 'KELURAHAN', '32.73.07', 'Sukawarna', 'Sukajadi', 'Kota Bandung', 'Jawa Barat', NULL, NULL, 'Asia/Jakarta', 'sukawarna sukawarna sukajadi kota bandung jawa barat'),
         ('32.73.07.1002', 'KELURAHAN', '32.73.07', 'Sukajadi', 'Sukajadi', 'Kota Bandung', 'Jawa Barat', NULL, NULL, 'Asia/Jakarta', 'sukajadi sukajadi sukajadi kota bandung jawa barat'),
         ('32.73.07.1003', 'KELURAHAN', '32.73.07', 'Sukajadi Baru', 'Sukajadi', 'Kota Bandung', 'Jawa Barat', NULL, NULL, 'Asia/Jakarta', 'sukajadi baru sukajadi baru sukajadi kota bandung jawa barat'),
         ('73', 'PROVINSI', NULL, 'Sulawesi Selatan', NULL, NULL, NULL, NULL, NULL, 'Asia/Makassar', 'sulawesi selatan sulawesi selatan'),
         ('73.71', 'KABKOTA', '73', 'Kota Makassar', NULL, NULL, 'Sulawesi Selatan', NULL, NULL, 'Asia/Makassar', 'makassar kota makassar sulawesi selatan'),
         ('73.71.01', 'KECAMATAN', '73.71', 'Sukamaju', NULL, 'Kota Makassar', 'Sulawesi Selatan', NULL, NULL, 'Asia/Makassar', 'sukamaju sukamaju kota makassar sulawesi selatan')"
    )
    .insert()
    .await?;
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// E09 categories

#[laravel::test]
async fn e09_lists_active_categories_in_order_with_an_icon(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    db::query!("UPDATE tbm_categories SET is_active = false WHERE slug = 'sate'")
        .update()
        .await?;
    db::query!("UPDATE tbm_categories SET icon_path = 'categories/bakso.png' WHERE slug = 'bakso-mie-ayam'")
        .update()
        .await?;

    let response = from_app!(app.get("/api/v1/categories")).await;
    response
        .assert_ok()
        .assert_header("cache-control", "public, max-age=3600")
        .assert_header_present("etag")
        .assert_header_present("x-ratelimit-remaining")
        .assert_json_count_at("data", 19)
        .assert_json(json!({ "data": [
            { "name": "Bakso & Mie Ayam", "slug": "bakso-mie-ayam" },
            { "slug": "nasi-goreng" },
        ]}));

    let body = response.json();
    let first = &body["data"][0];
    assert!(first["id"].is_i64());
    assert!(
        first["icon_url"]
            .as_str()
            .unwrap()
            .ends_with("/storage/categories/bakso.png")
    );
    assert!(
        body["data"][1]["icon_url"]
            .as_str()
            .unwrap()
            .ends_with("/icons/kategori-default.png")
    );
    assert!(
        body["data"]
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item.as_object().unwrap().len() == 4),
        "only id, name, slug, icon_url"
    );
    Ok(())
}

#[laravel::test]
async fn e09_answers_304_for_the_same_etag(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    let etag = from_app!(app.get("/api/v1/categories"))
        .await
        .assert_ok()
        .header("etag")
        .expect("etag")
        .to_owned();

    from_app!(app.get("/api/v1/categories"))
        .header("if-none-match", &etag)
        .await
        .assert_status(304);

    db::query!("UPDATE tbm_categories SET name = 'Bakso' WHERE slug = 'bakso-mie-ayam'")
        .update()
        .await?;
    from_app!(app.get("/api/v1/categories"))
        .header("if-none-match", &etag)
        .await
        .assert_ok();
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// D-21 version gate and X-App-Id on E09 / E19

#[laravel::test]
async fn missing_unreadable_or_old_versions_get_426(app: Application) {
    for version in [None, Some("versi-baru"), Some("1.0"), Some("0.9.9")] {
        let mut request = app
            .get("/api/v1/categories")
            .header("accept", "application/json")
            .header("x-app-id", "CUSTOMER");
        if let Some(version) = version {
            request = request.header("x-app-version", version);
        }
        request.await.assert_status(426).assert_json(json!({
            "code": "PERLU_PEMBARUAN",
            "message": "Ada versi baru aplikasi. Perbarui dulu untuk melanjutkan.",
        }));
    }

    app.get("/api/v1/areas?q=suka")
        .header("accept", "application/json")
        .await
        .assert_status(426)
        .assert_json(json!({ "code": "PERLU_PEMBARUAN" }));
}

fn merchant_needs_1_2() -> Application {
    app::testing::configure()
        .with_env("APP_MIN_VERSION_MERCHANT", "1.2.0")
        .create()
}

#[laravel::test(app = merchant_needs_1_2)]
async fn each_app_has_its_own_minimum_and_no_app_means_the_higher(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    let get = |app_id: Option<&'static str>, version: &'static str| {
        let request = app
            .get("/api/v1/categories")
            .header("accept", "application/json")
            .header("x-app-version", version);
        match app_id {
            Some(app_id) => request.header("x-app-id", app_id),
            None => request,
        }
    };

    get(Some("CUSTOMER"), "1.1.0").await.assert_ok();
    get(Some("MERCHANT"), "1.1.0").await.assert_status(426);
    get(Some("MERCHANT"), "1.2.0+77").await.assert_ok();
    get(None, "1.1.0").await.assert_status(426);
    get(None, "1.2.0").await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn an_unknown_app_id_is_422_before_the_version_check(app: Application) {
    app.get("/api/v1/categories")
        .header("accept", "application/json")
        .header("x-app-id", "ADMIN")
        .await
        .assert_status(422)
        .assert_json(json!({
            "code": "DATA_TIDAK_VALID",
            "errors": { "X-App-Id": ["Aplikasi tidak dikenal."] },
        }));
}

#[laravel::test]
async fn health_is_not_version_gated_nor_throttled(app: Application) {
    for _ in 0..70 {
        app.get("/api/v1/health").await.assert_ok();
    }
}

// ---------------------------------------------------------------------------------------------
// E10 app config

#[laravel::test]
async fn e10_sends_public_parameters_and_the_calling_apps_links(app: Application) -> laravel::Result<()> {
    support::masters().await?;

    let response = from_app!(app.get("/api/v1/app-config")).await;
    response.assert_ok().assert_json(json!({ "data": {
        "app": {
            "min_version": "1.0.0",
            "latest_version": "1.0.0",
            "play_store_url": "https://play.google.com/store/apps/details?id=id.kakilima.customer",
            "other_app_store_url": "https://play.google.com/store/apps/details?id=id.kakilima.merchant",
            "support_whatsapp": null,
        },
        "timezones": [
            { "id": "Asia/Jakarta", "label": "WIB", "offset": "+07:00" },
            { "id": "Asia/Makassar", "label": "WITA", "offset": "+08:00" },
            { "id": "Asia/Jayapura", "label": "WIT", "offset": "+09:00" },
        ],
    }}));

    let data = &response.json()["data"];
    assert_eq!(
        data["params"],
        json!({
            "lokasi.interval_kirim_detik": 30,
            "lokasi.jarak_kirim_meter": 50,
            "lokasi.mangkal_radius_m": 150,
            "pesanan.radius_antar_default_km": 2.0,
            "cari.radius_default_km": 3.0,
        })
    );
    for field in ["server_time", "updated_at"] {
        let text = data[field].as_str().unwrap();
        assert!(text.ends_with("+08:00"), "{field} uses X-Timezone: {text}");
    }

    db::query!("UPDATE tbs_settings SET value = '\"+6281100000000\"' WHERE code = 'kontak.wa_admin'")
        .update()
        .await?;
    app.get("/api/v1/app-config")
        .header("x-app-id", "MERCHANT")
        .await
        .assert_ok()
        .assert_json(json!({ "data": { "app": {
            "play_store_url": "https://play.google.com/store/apps/details?id=id.kakilima.merchant",
            "other_app_store_url": "https://play.google.com/store/apps/details?id=id.kakilima.customer",
            "support_whatsapp": "+6281100000000",
        }}}));
    Ok(())
}

#[laravel::test]
async fn e10_never_answers_426(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    app.get("/api/v1/app-config")
        .header("accept", "application/json")
        .header("x-app-id", "CUSTOMER")
        .header("x-app-version", "0.1.0")
        .await
        .assert_ok()
        .assert_json(json!({ "data": { "app": { "min_version": "1.0.0" } } }));
    Ok(())
}

#[laravel::test]
async fn e10_needs_a_known_app_id(app: Application) {
    for app_id in [None, Some("ADMIN")] {
        let mut request = app.get("/api/v1/app-config").header("accept", "application/json");
        if let Some(app_id) = app_id {
            request = request.header("x-app-id", app_id);
        }
        request.await.assert_status(422).assert_json(json!({
            "code": "DATA_TIDAK_VALID",
            "errors": { "X-App-Id": ["Aplikasi tidak dikenal."] },
        }));
    }
}

// ---------------------------------------------------------------------------------------------
// E19 areas

#[laravel::test]
async fn e19_finds_villages_first_then_districts(app: Application) -> laravel::Result<()> {
    areas().await?;

    let response = from_app!(app.get("/api/v1/areas?q=Sukajadi")).await;
    response
        .assert_ok()
        .assert_json_count_at("data", 3)
        .assert_json(json!({ "data": [
            {
                "code": "32.73.07.1002",
                "level": "KELURAHAN",
                "name": "Sukajadi",
                "label": "Sukajadi, Kec. Sukajadi, Kota Bandung",
                "timezone": "Asia/Jakarta",
            },
            { "code": "32.73.07.1003", "level": "KELURAHAN", "name": "Sukajadi Baru" },
            {
                "code": "32.73.07",
                "level": "KECAMATAN",
                "name": "Sukajadi",
                "label": "Kec. Sukajadi, Kota Bandung",
            },
        ]}));

    let village = &response.json()["data"][0];
    assert!(village["id"].is_i64());
    assert!(
        (village["lat"].as_f64().unwrap() - -6.8883309).abs() < 1e-6,
        "D-01: the district's centre"
    );
    assert!((village["lng"].as_f64().unwrap() - 107.5900203).abs() < 1e-6);
    Ok(())
}

#[laravel::test]
async fn e19_matches_further_words_on_the_parents_and_skips_areas_without_coordinates(
    app: Application,
) -> laravel::Result<()> {
    areas().await?;

    from_app!(app.get("/api/v1/areas?q=suka%20bandung&limit=2"))
        .await
        .assert_ok()
        .assert_json_count_at("data", 2);
    from_app!(app.get("/api/v1/areas?q=sukawarna%20makassar"))
        .await
        .assert_ok()
        .assert_json_count_at("data", 0);
    from_app!(app.get("/api/v1/areas?q=suka-warna"))
        .await
        .assert_ok()
        .assert_json_count_at("data", 0);
    from_app!(app.get("/api/v1/areas?q=SUKAWARNA"))
        .await
        .assert_ok()
        .assert_json_count_at("data", 1);
    from_app!(app.get("/api/v1/areas?q=sukamaju"))
        .await
        .assert_ok()
        .assert_json_count_at("data", 0);
    from_app!(app.get("/api/v1/areas?q=bandung"))
        .await
        .assert_ok()
        .assert_json_count_at("data", 0);
    Ok(())
}

#[laravel::test]
async fn e19_refuses_short_queries_and_limits_outside_1_to_20(app: Application) -> laravel::Result<()> {
    areas().await?;

    for q in ["", "su", "s.u", "%25%25%25"] {
        from_app!(app.get(format!("/api/v1/areas?q={q}")))
            .await
            .assert_status(422)
            .assert_json(json!({
                "code": "DATA_TIDAK_VALID",
                "errors": { "q": ["Ketik minimal 3 huruf nama daerah."] },
            }));
    }
    from_app!(app.get("/api/v1/areas"))
        .await
        .assert_status(422)
        .assert_json(json!({ "errors": { "q": ["Ketik minimal 3 huruf nama daerah."] } }));

    for limit in ["0", "21", "abc", "2.5"] {
        from_app!(app.get(format!("/api/v1/areas?q=suka&limit={limit}")))
            .await
            .assert_status(422)
            .assert_json(json!({ "errors": { "limit": ["Jumlah hasil harus 1 sampai 20."] } }));
    }
    from_app!(app.get("/api/v1/areas?q=su&limit=50"))
        .await
        .assert_status(422)
        .assert_json(json!({ "errors": { "q": ["Ketik minimal 3 huruf nama daerah."], "limit": ["Jumlah hasil harus 1 sampai 20."] } }));

    from_app!(app.get("/api/v1/areas?q=suka&limit=20"))
        .await
        .assert_ok()
        .assert_json_count_at("data", 4);
    from_app!(app.get("/api/v1/areas?q=suka&limit=1"))
        .await
        .assert_ok()
        .assert_json_count_at("data", 1);
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Guest browsing rate limit (§5.4, D-26)

#[laravel::test]
async fn one_install_id_gets_30_requests_a_minute_across_e09_e10_e19(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    areas().await?;

    for i in 0..30 {
        let uri = ["/api/v1/categories", "/api/v1/app-config", "/api/v1/areas?q=suka"][i % 3];
        from_app!(app.get(uri)).await.assert_ok();
    }

    let response = from_app!(app.get("/api/v1/areas?q=suka")).await;
    response
        .assert_status(429)
        .assert_header_present("retry-after")
        .assert_header("x-ratelimit-remaining", "0")
        .assert_json(json!({
            "code": "TERLALU_BANYAK_PERMINTAAN",
            "message": "Terlalu banyak permintaan. Coba lagi sebentar lagi.",
        }));
    let retry_after = response.json()["retry_after"].as_u64().unwrap();
    assert!((1..=60).contains(&retry_after), "{retry_after}");
    assert_eq!(
        response.header("retry-after").unwrap().parse::<u64>().unwrap(),
        retry_after
    );

    app.get("/api/v1/categories")
        .header("x-app-id", "CUSTOMER")
        .header("x-app-version", "1.0.0")
        .header("x-install-id", "11111111-2222-4333-8444-555555555555")
        .await
        .assert_ok();

    app.travel(2.minutes());
    from_app!(app.get("/api/v1/areas?q=suka")).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn one_ip_gets_60_requests_a_minute_whatever_the_install_id(app: Application) -> laravel::Result<()> {
    support::masters().await?;

    for i in 0..60 {
        app.get("/api/v1/app-config")
            .header("x-app-id", "CUSTOMER")
            .header("x-install-id", format!("00000000-0000-4000-8000-{i:012}"))
            .await
            .assert_ok();
    }

    app.get("/api/v1/app-config")
        .header("accept", "application/json")
        .header("x-app-id", "CUSTOMER")
        .header("x-install-id", "ffffffff-0000-4000-8000-000000000000")
        .await
        .assert_status(429)
        .assert_json(json!({ "code": "TERLALU_BANYAK_PERMINTAAN" }));

    app.get("/api/v1/app-config")
        .header("x-app-id", "CUSTOMER")
        .with_ip([203, 0, 113, 7])
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn rejected_requests_count_too(app: Application) {
    for _ in 0..60 {
        app.get("/api/v1/categories").await.assert_status(426);
    }
    app.get("/api/v1/categories")
        .header("accept", "application/json")
        .await
        .assert_status(429);
}

fn three_a_day() -> Application {
    app::testing::configure()
        .with_env("RATE_LIMIT_JELAJAH_IP_PER_HARI", "3")
        .create()
}

#[laravel::test(app = three_a_day)]
async fn the_daily_ip_limit_comes_from_config(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    for _ in 0..3 {
        app.get("/api/v1/app-config")
            .header("x-app-id", "CUSTOMER")
            .await
            .assert_ok();
    }
    app.get("/api/v1/app-config")
        .header("accept", "application/json")
        .header("x-app-id", "CUSTOMER")
        .await
        .assert_status(429);

    app.travel(2.minutes());
    app.get("/api/v1/app-config")
        .header("x-app-id", "CUSTOMER")
        .await
        .assert_status(429);
    Ok(())
}
