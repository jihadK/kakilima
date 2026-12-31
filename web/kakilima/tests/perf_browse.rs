//! U3-30 (PLAN-03 §5.4): E30 over 10.000 dummy sellers (DB3-3, `demo_cari_volume`), server cache
//! off. Slow and informational, so it is ignored by default:
//!
//! ```shell
//! cargo test --release --test perf_browse -- --ignored --nocapture
//! ```
//!
//! Prints `EXPLAIN (ANALYZE, BUFFERS)` of the `USUAL` query and the p50/p95/max of full HTTP
//! requests (routing, middleware, rate limit, query, JSON) inside the test transaction.

use std::time::{Duration, Instant};

use laravel::db;
use laravel::testing::prelude::*;

fn no_cache_no_limits() -> Application {
    app::testing::configure()
        .with_env("SEARCH_CACHE_TTL_SECONDS", "0")
        .with_env("RATE_LIMIT_JELAJAH_IP_PER_MENIT", "100000")
        .with_env("RATE_LIMIT_JELAJAH_IP_PER_HARI", "1000000")
        .create()
}

fn percentile(sorted: &[Duration], p: f64) -> Duration {
    let index = ((sorted.len() as f64 - 1.0) * p).round() as usize;
    sorted[index]
}

#[laravel::test(app = no_cache_no_limits)]
#[ignore = "U3-30 kinerja; jalankan manual dengan --ignored --nocapture"]
async fn e30_over_10000_sellers(app: Application) -> laravel::Result<()> {
    app::seeders::settings().await?;
    let started = Instant::now();
    app::seeders::demo_cari_volume().await?;
    db::query!("ANALYZE tbm_users, tbm_seller_profiles, tbm_seller_spots")
        .statement()
        .await?;
    let sellers = db::query!("SELECT count(*) FROM tbm_seller_profiles")
        .scalar::<i64>()
        .await?;
    let spots = db::query!("SELECT count(*) FROM tbm_seller_spots")
        .scalar::<i64>()
        .await?;
    println!("seeded {sellers:?} sellers, {spots:?} spots in {:?}", started.elapsed());

    // Mirror of `services::browse::usual_rows` around central Bandung: 5 km (most of the seeded
    // area, so a sequential scan is the cheaper plan) and 1 km (the index `(lat, lng)`).
    for radius_m in [5000.0_f64, 1000.0] {
        let (clat, clng) = (-6.91_f64, 107.625_f64);
        let bbox =
            app::domain::geo::BoundingBox::around(app::domain::geo::Coordinate::new(clat, clng).unwrap(), radius_m);
        let (min_lat, max_lat, min_lng, max_lng) = (bbox.min_lat, bbox.max_lat, bbox.min_lng, bbox.max_lng);
        let plan = db::query!(
            "EXPLAIN (ANALYZE, BUFFERS)
         SELECT n.seller_id, n.distance_m, p.business_name, k.name
         FROM (
             SELECT DISTINCT ON (s.seller_profile_id)
                    s.seller_profile_id AS seller_id, s.id AS spot_id, s.area_code,
                    2 * 6371008.8 * asin(least(1, sqrt(
                        power(sin(radians(s.lat::float8 - {clat}::float8) / 2), 2)
                        + cos(radians({clat}::float8)) * cos(radians(s.lat::float8))
                          * power(sin(radians(s.lng::float8 - {clng}::float8) / 2), 2)
                    ))) AS distance_m
             FROM tbm_seller_spots s
             WHERE s.deleted_at IS NULL
               AND s.lat BETWEEN {min_lat}::numeric AND {max_lat}::numeric
               AND s.lng BETWEEN {min_lng}::numeric AND {max_lng}::numeric
             ORDER BY s.seller_profile_id, distance_m, s.is_primary DESC, s.id
         ) n
         JOIN tbm_seller_profiles p ON p.id = n.seller_id
         JOIN tbm_users u ON u.id = p.user_id
         JOIN tbm_categories k ON k.id = p.category_id
         LEFT JOIN tbm_areas a ON a.code = n.area_code
         WHERE n.distance_m <= {radius_m}::float8
           AND p.verification_status = 'TERVERIFIKASI' AND p.deleted_at IS NULL
           AND u.deactivated_at IS NULL AND u.deleted_at IS NULL
         ORDER BY n.distance_m, lower(p.business_name), p.id
         LIMIT 51"
        )
        .select_as::<String>()
        .await?;
        println!("--- radius {radius_m} m\n{}", plan.join("\n"));
    }

    let mut cases = Vec::new();
    for step in 0..100 {
        // A grid of centres over the seeded area, radius 5 km; every 4th with a keyword.
        let lat = -6.96 + 0.1 * f64::from(step % 10) / 9.0;
        let lng = 107.56 + 0.13 * f64::from(step / 10) / 9.0;
        let q = if step % 4 == 0 { "&q=bakso" } else { "" };
        cases.push(format!(
            "/api/v1/sellers/nearby?lat={lat:.4}&lng={lng:.4}&radius_km=5{q}"
        ));
    }

    let mut timings = Vec::with_capacity(cases.len());
    let mut rows = 0;
    for uri in &cases {
        let begin = Instant::now();
        let response = app
            .get(uri)
            .header("x-app-id", "CUSTOMER")
            .header("x-app-version", "1.0.0")
            .await;
        timings.push(begin.elapsed());
        rows += response.assert_ok().json()["meta"]["count"].as_u64().unwrap();
    }
    timings.sort();
    println!(
        "E30 radius 5 km, {} requests, avg {} rows: p50 {:?}, p95 {:?}, max {:?}",
        timings.len(),
        rows / timings.len() as u64,
        percentile(&timings, 0.5),
        percentile(&timings, 0.95),
        timings.last().unwrap(),
    );
    assert!(
        percentile(&timings, 0.95) < Duration::from_millis(300),
        "NFR-02 server budget"
    );
    Ok(())
}
