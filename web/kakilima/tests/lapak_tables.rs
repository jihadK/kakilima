//! PLAN-02 §5: constraints of the catalog, schedule, session and live-position tables, plus the
//! dev seeders `demo_cari` / `demo_sesi` (PLAN-02 §10).

mod support;

use laravel::db;
use laravel::testing::prelude::*;

/// Runs a statement that must fail (the test transaction stays usable afterwards) and
/// checks that the error names the expected constraint or message.
macro_rules! assert_rejected {
    ($expected:expr, $query:expr) => {{
        let result = $query.statement().await;
        let Err(error) = result else {
            panic!("must be rejected: {}", $expected);
        };
        let error = format!("{error:?}");
        assert!(error.contains($expected), "expected `{}` in {error}", $expected);
    }};
}

struct Seller {
    profile_id: i64,
    user_id: i64,
}

async fn seller() -> laravel::Result<Seller> {
    let profile = support::verified_seller().await?;
    Ok(Seller {
        profile_id: profile.id as i64,
        user_id: profile.user_id as i64,
    })
}

async fn spot(profile_id: i64, name: &str) -> laravel::Result<i64> {
    Ok(db::query!(
        "INSERT INTO tbm_seller_spots (seller_profile_id, name, lat, lng, source)
         VALUES ({profile_id}, {name}, -6.89, 107.59, 'ADMIN') RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .expect("spot"))
}

async fn session(profile_id: i64) -> laravel::Result<i64> {
    Ok(db::query!(
        "INSERT INTO tbr_selling_sessions (seller_profile_id, start_lat, start_lng, start_mode, timezone)
         VALUES ({profile_id}, -6.89, 107.59, 'KELILING', 'Asia/Jakarta') RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .expect("session"))
}

#[laravel::test]
async fn products_check_price_name_stock_and_admin_hiding(_app: Application) -> laravel::Result<()> {
    let s = seller().await?;
    let p = s.profile_id;
    let admin = support::regular_admin().await?.id as i64;

    db::query!(
        "INSERT INTO tbm_products (seller_profile_id, name, price) VALUES
         ({p}, 'Es teh', 100), ({p}, 'Es teh', 10000000)"
    )
    .insert()
    .await?;
    assert_rejected!(
        "tbm_products_price_check",
        db::query!("INSERT INTO tbm_products (seller_profile_id, name, price) VALUES ({p}, 'Es teh', 99)")
    );
    assert_rejected!(
        "tbm_products_price_check",
        db::query!("INSERT INTO tbm_products (seller_profile_id, name, price) VALUES ({p}, 'Es teh', 10000001)")
    );
    assert_rejected!(
        "tbm_products_name_check",
        db::query!("INSERT INTO tbm_products (seller_profile_id, name, price) VALUES ({p}, ' a ', 1000)")
    );
    assert_rejected!(
        "tbm_products_track_stock_qty_check",
        db::query!(
            "INSERT INTO tbm_products (seller_profile_id, name, price, track_stock) VALUES ({p}, 'Tahu', 1000, true)"
        )
    );
    assert_rejected!(
        "tbm_products_stock_qty_check",
        db::query!(
            "INSERT INTO tbm_products (seller_profile_id, name, price, track_stock, stock_qty)
             VALUES ({p}, 'Tahu', 1000, true, 10000)"
        )
    );
    // AT2-06: stock 0 means Habis.
    assert_rejected!(
        "tbm_products_stock_zero_unavailable_check",
        db::query!(
            "INSERT INTO tbm_products (seller_profile_id, name, price, track_stock, stock_qty)
             VALUES ({p}, 'Tahu', 1000, true, 0)"
        )
    );
    db::query!(
        "INSERT INTO tbm_products (seller_profile_id, name, price, track_stock, stock_qty, is_available)
         VALUES ({p}, 'Tahu', 1000, true, 0, false)"
    )
    .insert()
    .await?;

    // AT2-08: hidden needs the Admin and a reason; showing again clears everything.
    assert_rejected!(
        "tbm_products_hidden_check",
        db::query!(
            "INSERT INTO tbm_products (seller_profile_id, name, price, hidden_by_admin_at)
             VALUES ({p}, 'Cabai', 1000, now())"
        )
    );
    assert_rejected!(
        "tbm_products_hidden_check",
        db::query!(
            "INSERT INTO tbm_products (seller_profile_id, name, price, hidden_note) VALUES ({p}, 'Cabai', 1000, 'x')"
        )
    );
    db::query!(
        "INSERT INTO tbm_products (seller_profile_id, name, price, hidden_by_admin_at, hidden_by_admin_id, hidden_reason_code)
         VALUES ({p}, 'Cabai', 1000, now(), {admin}, 'HARGA_TIDAK_WAJAR')"
    )
    .insert()
    .await?;
    Ok(())
}

#[laravel::test]
async fn product_photos_are_optional_and_paths_stay_inside_the_disk(_app: Application) -> laravel::Result<()> {
    let s = seller().await?;
    let p = s.profile_id;
    let product = db::query!(
        "INSERT INTO tbm_products (seller_profile_id, name, price) VALUES ({p}, 'Bakso', 15000) RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .expect("product");

    db::query!(
        "INSERT INTO tbm_product_photos (product_id, path, thumb_path)
         VALUES ({product}, 'products/2027/01/a.jpg', 'products/2027/01/a-thumb.jpg')"
    )
    .insert()
    .await?;
    for bad in ["../private/ktp.jpg", "/etc/passwd", "products/../../x.jpg"] {
        assert_rejected!(
            "tbm_product_photos_path_check",
            db::query!(
                "INSERT INTO tbm_product_photos (product_id, path, thumb_path) VALUES ({product}, {bad}, 'ok.jpg')"
            )
        );
    }

    // KPT-158: the public stall copy and its thumbnail come together.
    assert_rejected!(
        "tbm_seller_profiles_stall_photo_public_pair_check",
        db::query!("UPDATE tbm_seller_profiles SET stall_photo_public_path = 'stalls/a.jpg' WHERE id = {p}")
    );
    db::query!(
        "UPDATE tbm_seller_profiles
         SET stall_photo_public_path = 'stalls/a.jpg', stall_photo_thumb_path = 'stalls/a-thumb.jpg'
         WHERE id = {p}"
    )
    .statement()
    .await?;
    Ok(())
}

#[laravel::test]
async fn schedules_allow_crossing_midnight_but_not_equal_or_partial_minutes(_app: Application) -> laravel::Result<()> {
    let s = seller().await?;
    let spot = spot(s.profile_id, "Pasar").await?;

    db::query!(
        "INSERT INTO tbm_seller_spot_schedules (seller_spot_id, day_of_week, start_time, end_time) VALUES
         ({spot}, 1, '06:00', '10:00'), ({spot}, 6, '18:00', '02:00'), ({spot}, 7, '00:00', '23:59')"
    )
    .insert()
    .await?;
    for (day, start, end, constraint) in [
        (0_i16, "06:00", "10:00", "tbm_seller_spot_schedules_day_of_week_check"),
        (8, "06:00", "10:00", "tbm_seller_spot_schedules_day_of_week_check"),
        (2, "06:00", "06:00", "tbm_seller_spot_schedules_times_differ_check"),
        (2, "06:00:30", "10:00", "tbm_seller_spot_schedules_whole_minutes_check"),
    ] {
        assert_rejected!(
            constraint,
            db::query!(
                "INSERT INTO tbm_seller_spot_schedules (seller_spot_id, day_of_week, start_time, end_time)
                 VALUES ({spot}, {day}, {start}::time, {end}::time)"
            )
        );
    }
    Ok(())
}

#[laravel::test]
async fn a_seller_has_one_active_session_and_endings_name_their_actor(_app: Application) -> laravel::Result<()> {
    let s = seller().await?;
    let p = s.profile_id;
    let first = session(p).await?;

    assert_rejected!(
        "tbr_selling_sessions_active_unique",
        db::query!(
            "INSERT INTO tbr_selling_sessions (seller_profile_id, start_mode, timezone)
             VALUES ({p}, 'MANGKAL', 'Asia/Jakarta')"
        )
    );
    assert_rejected!(
        "tbr_selling_sessions_ended_together_check",
        db::query!("UPDATE tbr_selling_sessions SET ended_at = now() WHERE id = {first}")
    );
    assert_rejected!(
        "tbr_selling_sessions_reason_actor_check",
        db::query!(
            "UPDATE tbr_selling_sessions SET ended_at = now(), end_reason = 'AUTO_TANPA_LOKASI',
                 ended_by_type = 'PEDAGANG', ended_by_id = 1 WHERE id = {first}"
        )
    );
    assert_rejected!(
        "tbr_selling_sessions_ended_by_id_check",
        db::query!(
            "UPDATE tbr_selling_sessions SET ended_at = now(), end_reason = 'ADMIN_HENTIKAN',
                 ended_by_type = 'ADMIN' WHERE id = {first}"
        )
    );
    assert_rejected!(
        "tbr_selling_sessions_end_reason_check",
        db::query!(
            "UPDATE tbr_selling_sessions SET ended_at = now(), end_reason = 'SELESAI',
                 ended_by_type = 'SISTEM' WHERE id = {first}"
        )
    );
    db::query!(
        "UPDATE tbr_selling_sessions SET ended_at = now(), end_reason = 'AUTO_TANPA_LOKASI', ended_by_type = 'SISTEM'
         WHERE id = {first}"
    )
    .statement()
    .await?;
    session(p).await?;
    Ok(())
}

#[laravel::test]
async fn live_positions_keep_mode_spot_and_session_of_the_same_seller(_app: Application) -> laravel::Result<()> {
    let (a, b) = (seller().await?, seller().await?);
    let (pa, pb) = (a.profile_id, b.profile_id);
    let session_a = session(pa).await?;
    let spot_a = spot(pa, "Depan SDN 3").await?;
    let spot_b = spot(pb, "Pasar").await?;

    assert_rejected!(
        "tbr_seller_live_positions_spot_mode_check",
        db::query!(
            "INSERT INTO tbr_seller_live_positions (seller_profile_id, session_id, selling_mode, lat, lng, location_at, auto_end_at)
             VALUES ({pa}, {session_a}, 'MANGKAL', -6.89, 107.59, now(), now() + interval '1 hour')"
        )
    );
    assert_rejected!(
        "tbr_seller_live_positions_left_spot_check",
        db::query!(
            "INSERT INTO tbr_seller_live_positions (seller_profile_id, session_id, selling_mode, lat, lng, location_at, left_spot_at, auto_end_at)
             VALUES ({pa}, {session_a}, 'KELILING', -6.89, 107.59, now(), now(), now() + interval '1 hour')"
        )
    );
    assert_rejected!(
        "tbr_seller_live_positions_spot_fk",
        db::query!(
            "INSERT INTO tbr_seller_live_positions (seller_profile_id, session_id, selling_mode, lat, lng, location_at, current_spot_id, auto_end_at)
             VALUES ({pa}, {session_a}, 'MANGKAL', -6.89, 107.59, now(), {spot_b}, now() + interval '1 hour')"
        )
    );
    assert_rejected!(
        "tbr_seller_live_positions_session_fk",
        db::query!(
            "INSERT INTO tbr_seller_live_positions (seller_profile_id, session_id, selling_mode, lat, lng, location_at, auto_end_at)
             VALUES ({pb}, {session_a}, 'KELILING', -6.89, 107.59, now(), now() + interval '1 hour')"
        )
    );
    db::query!(
        "INSERT INTO tbr_seller_live_positions (seller_profile_id, session_id, selling_mode, lat, lng, location_at, current_spot_id, auto_end_at)
         VALUES ({pa}, {session_a}, 'MANGKAL', -6.89, 107.59, now(), {spot_a}, now() + interval '1 hour')"
    )
    .insert()
    .await?;
    let fillfactor =
        db::query!("SELECT array_to_string(reloptions, ',') FROM pg_class WHERE relname = 'tbr_seller_live_positions'")
            .scalar::<String>()
            .await?;
    assert_eq!(fillfactor.as_deref(), Some("fillfactor=70"));
    Ok(())
}

#[laravel::test]
async fn session_events_are_append_only_but_can_expire(_app: Application) -> laravel::Result<()> {
    let s = seller().await?;
    let (p, user) = (s.profile_id, s.user_id);
    let session = session(p).await?;

    let event = db::query!(
        "INSERT INTO tbh_selling_session_events (session_id, seller_profile_id, kind, to_value, lat, lng, actor_type, actor_id)
         VALUES ({session}, {p}, 'MULAI', 'KELILING', -6.89, 107.59, 'PEDAGANG', {user}) RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .expect("event");
    assert_rejected!(
        "append-only",
        db::query!("UPDATE tbh_selling_session_events SET to_value = 'MANGKAL' WHERE id = {event}")
    );
    assert_rejected!(
        "tbh_selling_session_events_kind_check",
        db::query!(
            "INSERT INTO tbh_selling_session_events (session_id, seller_profile_id, kind, actor_type)
             VALUES ({session}, {p}, 'LOKASI', 'SISTEM')"
        )
    );
    assert_rejected!(
        "tbh_selling_session_events_actor_id_check",
        db::query!(
            "INSERT INTO tbh_selling_session_events (session_id, seller_profile_id, kind, actor_type)
             VALUES ({session}, {p}, 'ISTIRAHAT', 'PEDAGANG')"
        )
    );
    // J2-03 retention deletes old events.
    db::query!("DELETE FROM tbh_selling_session_events WHERE id = {event}")
        .statement()
        .await?;
    Ok(())
}

#[laravel::test]
async fn the_dev_seeders_fill_catalog_schedules_and_live_sessions_idempotently(
    _app: Application,
) -> laravel::Result<()> {
    support::masters().await?;
    app::seeders::demo_sesi().await?;
    app::seeders::demo_sesi().await?;

    let hidden_reasons = db::query!("SELECT count(*) FROM tbm_reason_options WHERE reason_group = 'PRODUK_SEMBUNYI'")
        .scalar::<i64>()
        .await?;
    assert_eq!(hidden_reasons, Some(5));
    let products = db::query!("SELECT count(*) FROM tbm_products").scalar::<i64>().await?;
    assert_eq!(products, Some(12 + 200 + 6));
    let without_photo = db::query!(
        "SELECT count(*) FROM tbm_products p
         WHERE NOT EXISTS (SELECT 1 FROM tbm_product_photos f WHERE f.product_id = p.id) AND p.name = 'Es Teh Manis'"
    )
    .scalar::<i64>()
    .await?;
    assert_eq!(without_photo, Some(1));
    let hidden = db::query!("SELECT count(*) FROM tbm_products WHERE hidden_by_admin_at IS NOT NULL")
        .scalar::<i64>()
        .await?;
    assert_eq!(hidden, Some(1));
    let overnight = db::query!("SELECT count(*) FROM tbm_seller_spot_schedules WHERE end_time <= start_time")
        .scalar::<i64>()
        .await?;
    assert_eq!(overnight, Some(1));
    let schedules = db::query!("SELECT count(*) FROM tbm_seller_spot_schedules")
        .scalar::<i64>()
        .await?;
    assert_eq!(schedules, Some(9));
    let ten_spots = db::query!(
        "SELECT count(*) FROM tbm_seller_spots s JOIN tbm_seller_profiles p ON p.id = s.seller_profile_id
         WHERE p.business_name = 'Cilok Kang Asep' AND s.deleted_at IS NULL"
    )
    .scalar::<i64>()
    .await?;
    assert_eq!(ten_spots, Some(10));

    let live = db::query!(
        "SELECT count(*) FROM tbr_seller_live_positions l
         JOIN tbr_selling_sessions t ON t.id = l.session_id AND t.ended_at IS NULL
         JOIN tbm_seller_profiles p ON p.id = l.seller_profile_id AND p.selling_status <> 'OFFLINE'"
    )
    .scalar::<i64>()
    .await?;
    assert_eq!(live, Some(5));
    let left = db::query!("SELECT count(*) FROM tbr_seller_live_positions WHERE left_spot_at IS NOT NULL")
        .scalar::<i64>()
        .await?;
    assert_eq!(left, Some(1));
    let events = db::query!("SELECT count(*) FROM tbh_selling_session_events")
        .scalar::<i64>()
        .await?;
    assert_eq!(events, Some(5));
    Ok(())
}

#[laravel::test]
async fn the_volume_seeder_adds_2000_live_sessions(_app: Application) -> laravel::Result<()> {
    support::masters().await?;
    app::seeders::demo_cari_volume().await?;
    app::seeders::demo_cari_volume().await?;

    let live = db::query!(
        "SELECT count(*) FROM tbr_seller_live_positions l
         JOIN tbm_seller_profiles p ON p.id = l.seller_profile_id AND p.selling_status = 'BERJUALAN'
         JOIN tbr_selling_sessions t ON t.id = l.session_id AND t.ended_at IS NULL"
    )
    .scalar::<i64>()
    .await?;
    assert_eq!(live, Some(2000));
    let mangkal = db::query!(
        "SELECT count(*) FROM tbr_seller_live_positions l
         JOIN tbm_seller_spots s ON s.id = l.current_spot_id AND s.lat = l.lat AND s.lng = l.lng
         WHERE l.selling_mode = 'MANGKAL'"
    )
    .scalar::<i64>()
    .await?;
    assert_eq!(mangkal, Some(1000));
    Ok(())
}
