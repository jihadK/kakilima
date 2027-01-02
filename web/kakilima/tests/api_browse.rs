//! PLAN-03 Tahap A: E30 `GET /sellers/nearby` and E31 `GET /sellers/{id}` with PLAN-01 data
//! (verified sellers with saved spots show as `USUAL`). Uses the dev seeder `demo_cari`.

mod support;

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use app::domain::geo::{self, Coordinate};
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::Value;

const INSTALL: &str = "3f2504e0-4f89-41d3-9a0c-0305e82c3301";

/// Sukajadi, Bandung, as the phone reports it; the server must only ever use (-6.890, 107.594).
const LAT: &str = "-6.8899123";
const LNG: &str = "107.5938765";

macro_rules! from_app {
    ($request:expr) => {
        $request
            .header("accept", "application/json")
            .header("x-app-id", "CUSTOMER")
            .header("x-app-version", "1.0.0")
            .header("x-app-platform", "android")
            .header("x-timezone", "Asia/Jakarta")
            .header("x-install-id", INSTALL)
    };
}

fn nearby(query: &str) -> String {
    format!("/api/v1/sellers/nearby?lat={LAT}&lng={LNG}{query}")
}

async fn seed() -> laravel::Result<()> {
    support::masters().await?;
    db::query!(
        "INSERT INTO tbm_areas (code, level, parent_code, name, district_name, city_name, province_name, lat, lng, timezone, search_text) VALUES
         ('32', 'PROVINSI', NULL, 'Jawa Barat', NULL, NULL, NULL, -6.9, 107.6, 'Asia/Jakarta', 'jawa barat'),
         ('32.73', 'KABKOTA', '32', 'Kota Bandung', NULL, NULL, 'Jawa Barat', -6.91, 107.61, 'Asia/Jakarta', 'bandung'),
         ('32.73.07', 'KECAMATAN', '32.73', 'Sukajadi', NULL, 'Kota Bandung', 'Jawa Barat', -6.888, 107.59, 'Asia/Jakarta', 'sukajadi'),
         ('32.73.07.1002', 'KELURAHAN', '32.73.07', 'Sukajadi', 'Sukajadi', 'Kota Bandung', 'Jawa Barat', NULL, NULL, 'Asia/Jakarta', 'sukajadi sukajadi')"
    )
    .insert()
    .await?;
    app::seeders::demo_cari().await
}

async fn seller_id(name: &str) -> laravel::Result<i64> {
    Ok(
        db::query!("SELECT id FROM tbm_seller_profiles WHERE business_name = {name}")
            .scalar::<i64>()
            .await?
            .expect("seeded seller"),
    )
}

fn names(body: &Value) -> Vec<String> {
    body["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["business_name"].as_str().unwrap().to_owned())
        .collect()
}

fn keys(value: &Value) -> BTreeSet<String> {
    value.as_object().unwrap().keys().cloned().collect()
}

fn set(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

/// A verified KELILING seller with one spot `metres_north` of the rounded test centre.
async fn seller_north_of_center(name: &str, metres_north: f64) -> laravel::Result<()> {
    let lat = -6.890 + metres_north / (geo::EARTH_RADIUS_M.to_radians());
    let phone = format!("+6280099{:06}", metres_north as i64);
    let user = db::query!("INSERT INTO tbm_users (phone) VALUES ({phone}) RETURNING id")
        .scalar::<i64>()
        .await?
        .unwrap();
    let profile = db::query!(
        "INSERT INTO tbm_seller_profiles (user_id, business_name, category_id, seller_type, stall_photo_path,
                                          registration_channel, verification_status, verified_at)
         SELECT {user}, {name}, id, 'KELILING', 'x.jpg', 'ADMIN', 'TERVERIFIKASI', now()
         FROM tbm_categories WHERE slug = 'lainnya'
         RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .unwrap();
    db::query!(
        "INSERT INTO tbm_seller_spots (seller_profile_id, name, lat, lng, is_primary, source)
         VALUES ({profile}, 'Titik uji', {lat}::numeric, 107.594, true, 'ADMIN')"
    )
    .insert()
    .await?;
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// E30 contract, visibility, order

#[laravel::test]
async fn e30_lists_verified_sellers_with_a_saved_spot_as_usual(app: Application) -> laravel::Result<()> {
    seed().await?;

    let response = from_app!(app.get(nearby(""))).await;
    response
        .assert_ok()
        .assert_header("cache-control", "public, max-age=10")
        .assert_header_present("x-ratelimit-remaining")
        .assert_json(json!({ "meta": {
            "center": { "lat": -6.89, "lng": 107.594 },
            "radius_km": 3.0,
            "radius_max_km": 6.0,
            "count": 4,
            "limit": 50,
            "has_more": false,
            "refresh_after_s": 15,
        }}));
    let body = response.json();

    // U3-15 order; U3-06/U3-07: no spot, NONAKTIF, MENUNGGU_VERIFIKASI, deactivated account and
    // far-away cities never appear.
    assert_eq!(
        names(&body),
        [
            "Bakso Pak Darto",
            "Sayur Bu Tini",
            "Es Kelapa Bu Nining",
            "Soto Mang Udin"
        ]
    );
    assert!(body["meta"]["server_time"].as_str().unwrap().ends_with("+07:00"));

    let first = &body["data"][0];
    assert_eq!(
        keys(first),
        set(&[
            "id",
            "business_name",
            "category",
            "seller_type",
            "seller_type_label",
            "stall_photo_url",
            "presence",
            "selling_status",
            "selling_status_label",
            "selling_mode",
            "selling_mode_label",
            "position",
            "spot",
            "distance_m",
            "distance_label",
            "delivery_available",
            "delivery_fee",
            "completion",
            "matched_products",
            "schedule_today",
            "timezone",
            "timezone_label",
        ])
    );
    assert_eq!(
        first,
        &json!({
            "id": seller_id("Bakso Pak Darto").await?,
            "business_name": "Bakso Pak Darto",
            "category": first["category"].clone(),
            "seller_type": "KELILING",
            "seller_type_label": "Keliling",
            "stall_photo_url": null,
            "presence": "USUAL",
            "selling_status": "OFFLINE",
            "selling_status_label": "Tidak Berjualan",
            "selling_mode": null,
            "selling_mode_label": null,
            "position": { "lat": -6.8902, "lng": 107.593 },
            "spot": first["spot"].clone(),
            "distance_m": first["distance_m"].clone(),
            "distance_label": "± 100 m",
            "delivery_available": false,
            "delivery_fee": null,
            "completion": { "is_new": true, "percent": null, "orders": null, "label": "Pedagang baru" },
            "matched_products": [],
            "schedule_today": null,
            "timezone": "Asia/Jakarta",
            "timezone_label": "WIB",
        })
    );
    assert_eq!(first["category"]["name"], "Bakso & Mie Ayam");
    assert!(
        first["category"]["icon_url"]
            .as_str()
            .unwrap()
            .ends_with("/icons/kategori-default.png")
    );
    assert_eq!(
        first["spot"],
        json!({ "id": first["spot"]["id"].clone(), "name": "Depan SDN 3", "landmark": "Sebelah warung Bu Ani", "area_label": "Sukajadi" })
    );

    // U3-05: one row per seller, at the nearest saved spot (with its free-text area name, U3-24).
    let sayur = &body["data"][1];
    assert_eq!(sayur["spot"]["name"], "Gang Mawar");
    assert_eq!(sayur["spot"]["area_label"], "Kampung Cibogo");
    assert_eq!(body["data"][3]["seller_type_label"], "Keliling & Mangkal");

    // U3-19: distances from the rounded centre.
    let center = Coordinate::new(-6.89, 107.594).unwrap();
    for item in body["data"].as_array().unwrap() {
        let point = Coordinate::new(
            item["position"]["lat"].as_f64().unwrap(),
            item["position"]["lng"].as_f64().unwrap(),
        )
        .unwrap();
        let expected = geo::distance_m(center, point);
        let actual = item["distance_m"].as_f64().unwrap();
        assert!((expected - actual).abs() <= 1.0, "{expected} vs {actual}");
    }

    // AT3-15 / U3-29a: no phone number anywhere.
    let text = response.text();
    assert!(!text.contains("+62") && !text.contains("phone"), "{text}");
    Ok(())
}

#[laravel::test]
async fn e30_answers_the_same_with_or_without_a_token(app: Application) -> laravel::Result<()> {
    seed().await?;
    let guest = from_app!(app.get(nearby(""))).await.assert_ok().json();
    let logged_in = from_app!(app.get(nearby("")))
        .header("authorization", "Bearer token-pembeli-uji")
        .await
        .assert_ok()
        .json();
    assert_eq!(guest["data"], logged_in["data"]);
    Ok(())
}

#[laravel::test]
async fn e30_is_empty_far_from_any_seller(app: Application) -> laravel::Result<()> {
    seed().await?;
    from_app!(app.get("/api/v1/sellers/nearby?lat=-7.8&lng=110.36"))
        .await
        .assert_ok()
        .assert_json(json!({ "data": [], "meta": { "count": 0, "has_more": false } }));

    // WITA seller near Makassar.
    from_app!(app.get("/api/v1/sellers/nearby?lat=-5.148&lng=119.433"))
        .await
        .assert_ok()
        .assert_json(json!({ "data": [{ "business_name": "Coto Daeng Sitti", "timezone": "Asia/Makassar", "timezone_label": "WITA" }] }));
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Keyword, filters, radius, limit

#[laravel::test]
async fn e30_keyword_matches_business_or_category_name_literally(app: Application) -> laravel::Result<()> {
    seed().await?;

    let get = |q: &'static str| from_app!(app.get(nearby(&format!("&q={q}"))));
    assert_eq!(names(&get("bakso").await.assert_ok().json()), ["Bakso Pak Darto"]);
    assert_eq!(
        names(&get("%20BAKSO%20%20PAK!").await.assert_ok().json()),
        ["Bakso Pak Darto"]
    );
    assert_eq!(
        names(&get("bumbu").await.assert_ok().json()),
        ["Sayur Bu Tini"],
        "category name"
    );
    assert_eq!(
        names(&get("mie").await.assert_ok().json()),
        ["Bakso Pak Darto"],
        "category Bakso & Mie Ayam"
    );
    // U3-11: `%` and `_` are letters, not wildcards.
    get("ba%25so").await.assert_ok().assert_json_count_at("data", 0);
    get("b_kso").await.assert_ok().assert_json_count_at("data", 0);
    // KP3-11: spot names are not searched.
    get("mawar").await.assert_ok().assert_json_count_at("data", 0);
    // An empty or blank `q` is no keyword.
    get("").await.assert_ok().assert_json_count_at("data", 4);
    get("%20%20%20").await.assert_ok().assert_json_count_at("data", 4);
    get("!!").await.assert_status(422);

    for (q, message) in [
        ("b", "Ketik minimal 2 huruf."),
        (
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "Kata kunci maksimal 40 huruf.",
        ),
    ] {
        get(q).await.assert_status(422).assert_json(json!({
            "code": "DATA_TIDAK_VALID",
            "errors": { "q": [message] },
        }));
    }
    Ok(())
}

#[laravel::test]
async fn e30_filters_by_category_even_when_inactive(app: Application) -> laravel::Result<()> {
    seed().await?;
    let soto = db::query!("SELECT id FROM tbm_categories WHERE slug = 'soto-sop'")
        .scalar::<i64>()
        .await?
        .unwrap();
    db::query!("UPDATE tbm_categories SET is_active = false WHERE id = {soto}")
        .update()
        .await?;

    let response = from_app!(app.get(nearby(&format!("&category_id={soto}")))).await;
    assert_eq!(names(&response.assert_ok().json()), ["Soto Mang Udin"]);

    for bad in ["999999", "abc", "0"] {
        from_app!(app.get(nearby(&format!("&category_id={bad}"))))
            .await
            .assert_status(422)
            .assert_json(json!({ "errors": { "category_id": ["Kategori tidak ditemukan."] } }));
    }
    db::query!("UPDATE tbm_categories SET deleted_at = now() WHERE id = {soto}")
        .update()
        .await?;
    from_app!(app.get(nearby(&format!("&category_id={soto}"))))
        .await
        .assert_status(422);
    Ok(())
}

#[laravel::test]
async fn e30_mode_uses_the_seller_type_and_delivery_never_matches_usual(app: Application) -> laravel::Result<()> {
    seed().await?;

    let mangkal = from_app!(app.get(nearby("&mode=MANGKAL"))).await.assert_ok().json();
    assert_eq!(
        names(&mangkal),
        ["Sayur Bu Tini", "Soto Mang Udin"],
        "KEDUANYA matches both"
    );
    let keliling = from_app!(app.get(nearby("&mode=KELILING"))).await.assert_ok().json();
    assert_eq!(
        names(&keliling),
        ["Bakso Pak Darto", "Es Kelapa Bu Nining", "Soto Mang Udin"]
    );

    from_app!(app.get(nearby("&delivery=true")))
        .await
        .assert_ok()
        .assert_json_count_at("data", 0);
    from_app!(app.get(nearby("&delivery=false")))
        .await
        .assert_ok()
        .assert_json_count_at("data", 4);

    from_app!(app.get(nearby("&mode=KEDUANYA")))
        .await
        .assert_status(422)
        .assert_json(json!({ "errors": { "mode": ["Pilih Keliling atau Mangkal."] } }));
    from_app!(app.get(nearby("&delivery=ya")))
        .await
        .assert_status(422)
        .assert_json(json!({ "errors": { "delivery": ["Pilihan antar tidak valid."] } }));
    Ok(())
}

#[laravel::test]
async fn e30_radius_defaults_caps_and_cuts_at_the_edge(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    seller_north_of_center("Lapak Dalam", 990.0).await?;
    seller_north_of_center("Lapak Luar", 1010.0).await?;
    seller_north_of_center("Lapak Jauh", 5900.0).await?;

    let inside = from_app!(app.get(nearby("&radius_km=1"))).await.assert_ok().json();
    assert_eq!(names(&inside), ["Lapak Dalam"]);
    assert_eq!(inside["meta"]["radius_km"], json!(1.0));
    assert_eq!(inside["data"][0]["distance_label"], "1,0 km");

    from_app!(app.get(nearby("")))
        .await
        .assert_ok()
        .assert_json(json!({ "meta": { "radius_km": 3.0, "count": 2 } }));
    from_app!(app.get(nearby("&radius_km=20")))
        .await
        .assert_ok()
        .assert_json(json!({ "meta": { "radius_km": 6.0, "count": 3 } }));
    for (radius, message) in [("0.1", "Radius minimal 0,5 km."), ("tiga", "Radius tidak valid.")] {
        from_app!(app.get(nearby(&format!("&radius_km={radius}"))))
            .await
            .assert_status(422)
            .assert_json(json!({ "errors": { "radius_km": [message] } }));
    }

    // W09 changes the default and the cap (2 ×).
    db::query!("UPDATE tbs_settings SET value = '5.0' WHERE code = 'cari.radius_default_km'")
        .update()
        .await?;
    from_app!(app.get(nearby("&radius_km=20")))
        .await
        .assert_ok()
        .assert_json(json!({ "meta": { "radius_km": 10.0, "radius_max_km": 10.0 } }));
    Ok(())
}

#[laravel::test]
async fn e30_returns_at_most_50_and_says_there_are_more(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    db::query!(
        "WITH users AS (
             INSERT INTO tbm_users (phone)
             SELECT '+62800980' || lpad(i::text, 5, '0') FROM generate_series(1, 60) AS i
             RETURNING id, substr(phone, 10)::int AS n
         ), profiles AS (
             INSERT INTO tbm_seller_profiles (user_id, business_name, category_id, seller_type, stall_photo_path,
                                              registration_channel, verification_status, verified_at)
             SELECT u.id, 'Lapak ' || lpad(u.n::text, 2, '0'), (SELECT min(id) FROM tbm_categories), 'MANGKAL',
                    'x.jpg', 'ADMIN', 'TERVERIFIKASI', now()
             FROM users u
             RETURNING id, business_name
         )
         INSERT INTO tbm_seller_spots (seller_profile_id, name, lat, lng, is_primary, source)
         SELECT id, 'Titik', -6.890 + substr(business_name, 7)::int * 0.0001, 107.594, true, 'ADMIN' FROM profiles"
    )
    .insert()
    .await?;

    let body = from_app!(app.get(nearby(""))).await.assert_ok().json();
    assert_eq!(body["meta"]["count"], 50);
    assert_eq!(body["meta"]["has_more"], true);
    let listed = names(&body);
    assert_eq!(listed.first().map(String::as_str), Some("Lapak 01"));
    assert_eq!(listed.last().map(String::as_str), Some("Lapak 50"));
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Validation, version gate, shared rate limit

#[laravel::test]
async fn e30_needs_a_location_inside_indonesia(app: Application) -> laravel::Result<()> {
    seed().await?;
    let cases = [
        (
            "lat=40&lng=107.6",
            json!({ "lat": ["Lokasi di luar jangkauan layanan."] }),
        ),
        ("lat=-6.9&lng=abc", json!({ "lng": ["Lokasi tidak valid."] })),
        ("lng=107.6", json!({ "lat": ["Lokasi wajib diisi."] })),
        (
            "lat=-6.9&lng=150",
            json!({ "lng": ["Lokasi di luar jangkauan layanan."] }),
        ),
        (
            "lat=&lng=&q=b&mode=x",
            json!({
                "lat": ["Lokasi wajib diisi."],
                "lng": ["Lokasi wajib diisi."],
                "q": ["Ketik minimal 2 huruf."],
                "mode": ["Pilih Keliling atau Mangkal."],
            }),
        ),
    ];
    for (query, errors) in cases {
        let response = from_app!(app.get(format!("/api/v1/sellers/nearby?{query}"))).await;
        response
            .assert_status(422)
            .assert_header_missing("cache-control")
            .assert_json(json!({ "code": "DATA_TIDAK_VALID", "message": "Periksa kembali isian Anda." }));
        assert_eq!(response.json()["errors"], errors, "{query}");
    }
    Ok(())
}

#[laravel::test]
async fn e30_and_e31_are_version_gated_and_check_the_app_id(app: Application) -> laravel::Result<()> {
    seed().await?;
    let id = seller_id("Bakso Pak Darto").await?;
    for uri in [nearby(""), format!("/api/v1/sellers/{id}")] {
        app.get(&uri)
            .header("accept", "application/json")
            .header("x-app-id", "CUSTOMER")
            .await
            .assert_status(426)
            .assert_json(json!({ "code": "PERLU_PEMBARUAN" }));
        app.get(&uri)
            .header("accept", "application/json")
            .header("x-app-id", "ADMIN")
            .header("x-app-version", "1.0.0")
            .await
            .assert_status(422)
            .assert_json(json!({ "errors": { "X-App-Id": ["Aplikasi tidak dikenal."] } }));
    }
    Ok(())
}

#[laravel::test]
async fn e30_e31_share_the_guest_browsing_count_with_e09(app: Application) -> laravel::Result<()> {
    seed().await?;
    let id = seller_id("Sayur Bu Tini").await?;
    let uris = [
        nearby(""),
        format!("/api/v1/sellers/{id}"),
        "/api/v1/categories".to_owned(),
    ];

    for i in 0..30 {
        from_app!(app.get(&uris[i % 3])).await.assert_ok();
    }
    let response = from_app!(app.get(nearby(""))).await;
    response
        .assert_status(429)
        .assert_header_present("retry-after")
        .assert_json(json!({ "code": "TERLALU_BANYAK_PERMINTAAN" }));
    assert!(response.json()["retry_after"].as_u64().unwrap() >= 1);
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Cache and privacy

#[laravel::test]
async fn e30_caches_each_rounded_cell_for_15_seconds(app: Application) -> laravel::Result<()> {
    seed().await?;
    from_app!(app.get(nearby("&q=bakso")))
        .await
        .assert_ok()
        .assert_json_count_at("data", 1);

    db::query!(
        "UPDATE tbm_seller_profiles SET verification_status = 'NONAKTIF' WHERE business_name = 'Bakso Pak Darto'"
    )
    .update()
    .await?;

    // Same 3-decimal cell, so the same cached answer (U3-36).
    from_app!(app.get("/api/v1/sellers/nearby?lat=-6.8902&lng=107.5941&q=bakso"))
        .await
        .assert_ok()
        .assert_json_count_at("data", 1);

    // AT3-25: gone once the cache expires.
    app.travel(16.seconds());
    from_app!(app.get(nearby("&q=bakso")))
        .await
        .assert_ok()
        .assert_json_count_at("data", 0);
    Ok(())
}

/// Every span and event while the test runs, as text.
#[derive(Clone, Default)]
struct Captured(Arc<Mutex<String>>);

struct Fields<'a>(&'a mut String);

impl tracing::field::Visit for Fields<'_> {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        let _ = write!(self.0, " {}={:?}", field.name(), value);
    }
}

static SPAN_IDS: AtomicU64 = AtomicU64::new(1);

impl tracing::Subscriber for Captured {
    fn enabled(&self, _: &tracing::Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, span: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        let mut text = self.0.lock().unwrap();
        let _ = write!(text, "\n[span {}]", span.metadata().name());
        span.record(&mut Fields(&mut text));
        tracing::span::Id::from_u64(SPAN_IDS.fetch_add(1, Ordering::Relaxed))
    }

    fn record(&self, _: &tracing::span::Id, values: &tracing::span::Record<'_>) {
        values.record(&mut Fields(&mut self.0.lock().unwrap()));
    }

    fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}

    fn event(&self, event: &tracing::Event<'_>) {
        let mut text = self.0.lock().unwrap();
        let _ = write!(text, "\n[{}]", event.metadata().target());
        event.record(&mut Fields(&mut text));
    }

    fn enter(&self, _: &tracing::span::Id) {}

    fn exit(&self, _: &tracing::span::Id) {}
}

#[laravel::test]
async fn buyer_coordinates_never_reach_the_logs(app: Application) -> laravel::Result<()> {
    seed().await?;
    let id = seller_id("Sayur Bu Tini").await?;
    let captured = Captured::default();
    let guard = tracing::subscriber::set_default(captured.clone());

    from_app!(app.get(nearby("&q=sayur"))).await.assert_ok();
    from_app!(app.get(format!("/api/v1/sellers/{id}?lat={LAT}&lng={LNG}")))
        .await
        .assert_ok();
    from_app!(app.get("/api/v1/sellers/nearby?lat=-6.8899123&lng=abc"))
        .await
        .assert_status(422);
    drop(guard);

    let text = captured.0.lock().unwrap().clone();
    assert!(text.contains("/api/v1/sellers/nearby"), "capture works: {text}");
    for needle in ["6.8899", "107.5938", "6.89|", "6.890", "107.594"] {
        assert!(!text.contains(needle), "{needle} logged:\n{text}");
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// E31 Detail Lapak

#[laravel::test]
async fn e31_shows_the_profile_and_every_saved_spot(app: Application) -> laravel::Result<()> {
    seed().await?;
    // Wednesday 12.00 WIB: Pasar Sederhana (Sen–Jum) has a schedule today, Gang Mawar (Sab) not.
    app.travel_to("2027-01-06T05:00:00Z".parse::<jiff::Timestamp>().unwrap());
    let id = seller_id("Sayur Bu Tini").await?;

    let response = from_app!(app.get(format!("/api/v1/sellers/{id}?lat={LAT}&lng={LNG}"))).await;
    response
        .assert_ok()
        .assert_header("cache-control", "public, max-age=10");
    let data = &response.json()["data"];
    assert_eq!(
        keys(data),
        set(&[
            "id",
            "business_name",
            "category",
            "seller_type",
            "seller_type_label",
            "stall_photo_url",
            "presence",
            "selling_status",
            "selling_status_label",
            "selling_mode",
            "selling_mode_label",
            "status_text",
            "position",
            "distance_m",
            "distance_label",
            "delivery",
            "completion",
            "contact_available",
            "spots",
            "timezone",
            "timezone_label",
        ])
    );
    assert_eq!(data["presence"], "USUAL");
    assert_eq!(data["selling_status"], "OFFLINE");
    assert_eq!(data["status_text"], "Tidak sedang berjualan");
    assert_eq!(data["position"], Value::Null);
    assert_eq!(data["contact_available"], true);
    assert_eq!(data["category"]["name"], "Sayur & Bumbu Dapur");
    assert_eq!(
        data["delivery"],
        json!({ "enabled": false, "available_now": false, "fee": null, "radius_km": null, "available_here": false, "label": null })
    );
    assert_eq!(data["completion"]["label"], "Pedagang baru");

    // AT3-05: primary spot first; distance to the nearest spot (Gang Mawar).
    let nearest = geo::distance_m(
        Coordinate::new(-6.89, 107.594).unwrap(),
        Coordinate::new(-6.887, 107.59).unwrap(),
    );
    let spots = data["spots"].as_array().unwrap();
    assert_eq!(spots.len(), 2);
    assert_eq!(spots[0]["name"], "Pasar Sederhana");
    assert_eq!(
        spots[1],
        json!({
            "id": spots[1]["id"].clone(),
            "name": "Gang Mawar",
            "address": null,
            "landmark": null,
            "area_label": "Kampung Cibogo",
            "photo_url": null,
            "lat": -6.887,
            "lng": 107.59,
            // 0.5.1: metres from the rounded centre to this spot.
            "distance_m": nearest.round() as u64,
            "is_current": false,
            // 0.5.2: PLAN-02 schedules, stall time (KPT-142 overnight row).
            "schedules": [{
                "days": [6],
                "days_label": "Sab",
                "start": "18:00",
                "end": "02:00",
                "hours_label": "18.00–02.00",
                "crosses_midnight": true,
            }],
            "schedule_label": "Sab 18.00–02.00",
            "is_today": false,
        })
    );
    assert_eq!(spots[0]["is_today"], true);
    assert_eq!(spots[0]["schedule_label"], "Sen–Jum 06.00–10.00");
    assert!((data["distance_m"].as_f64().unwrap() - nearest).abs() <= 1.0);

    assert!(!response.text().contains("+62"));
    Ok(())
}

#[laravel::test]
async fn e31_without_a_location_or_spots(app: Application) -> laravel::Result<()> {
    seed().await?;
    let es = seller_id("Es Kelapa Bu Nining").await?;
    from_app!(app.get(format!("/api/v1/sellers/{es}")))
        .await
        .assert_ok()
        .assert_json(json!({ "data": {
            "distance_m": null,
            "distance_label": null,
            "delivery": { "enabled": true, "available_now": false, "fee": 3000, "radius_km": 1.0, "available_here": null, "label": null },
        }}));

    let soto = seller_id("Soto Mang Udin").await?;
    from_app!(app.get(format!("/api/v1/sellers/{soto}")))
        .await
        .assert_ok()
        .assert_json(json!({ "data": { "contact_available": false } }));

    // U3-06: no saved spot → still 200, no presence.
    let martabak = seller_id("Martabak Bang Jago").await?;
    from_app!(app.get(format!("/api/v1/sellers/{martabak}?lat={LAT}&lng={LNG}")))
        .await
        .assert_ok()
        .assert_json(json!({ "data": { "presence": null, "spots": [], "distance_m": null, "status_text": "Tidak sedang berjualan" } }));

    let coto = seller_id("Coto Daeng Sitti").await?;
    from_app!(app.get(format!("/api/v1/sellers/{coto}")))
        .await
        .assert_ok()
        .assert_json(json!({ "data": { "timezone": "Asia/Makassar", "timezone_label": "WITA" } }));
    Ok(())
}

#[laravel::test]
async fn e31_hides_sellers_that_may_not_be_shown(app: Application) -> laravel::Result<()> {
    seed().await?;
    let mut ids = Vec::new();
    for name in ["Nasi Goreng Pak Kumis", "Seblak Teh Rina", "Bakso Granat Bu Ida"] {
        ids.push(seller_id(name).await?);
    }
    let deleted = seller_id("Kopi Keliling Mas Bayu").await?;
    db::query!("UPDATE tbm_seller_profiles SET deleted_at = now() WHERE id = {deleted}")
        .update()
        .await?;
    ids.push(deleted);
    ids.push(9_999_999);

    for id in ids {
        from_app!(app.get(format!("/api/v1/sellers/{id}")))
            .await
            .assert_status(404)
            .assert_header_missing("cache-control")
            .assert_json(json!({ "code": "TIDAK_DITEMUKAN", "message": "Lapak tidak ditemukan." }));
    }
    from_app!(app.get("/api/v1/sellers/abc"))
        .await
        .assert_status(404)
        .assert_json(json!({ "code": "TIDAK_DITEMUKAN" }));
    Ok(())
}

#[laravel::test]
async fn e31_location_must_come_in_pairs_inside_indonesia(app: Application) -> laravel::Result<()> {
    seed().await?;
    let id = seller_id("Sayur Bu Tini").await?;
    from_app!(app.get(format!("/api/v1/sellers/{id}?lat=-6.9")))
        .await
        .assert_status(422)
        .assert_json(json!({ "errors": { "lng": ["Lokasi wajib diisi."] } }));
    from_app!(app.get(format!("/api/v1/sellers/{id}?lat=10&lng=107")))
        .await
        .assert_status(422)
        .assert_json(json!({ "errors": { "lat": ["Lokasi di luar jangkauan layanan."] } }));
    Ok(())
}

#[laravel::test]
async fn e32_is_not_served_yet_and_e33_needs_a_token(app: Application) -> laravel::Result<()> {
    seed().await?;
    let id = seller_id("Sayur Bu Tini").await?;
    from_app!(app.get(format!("/api/v1/sellers/{id}/products")))
        .await
        .assert_status(404);
    from_app!(app.post(format!("/api/v1/sellers/{id}/contact")))
        .await
        .assert_status(401);
    Ok(())
}
