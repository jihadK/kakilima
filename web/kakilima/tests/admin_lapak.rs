//! PLAN-02a Admin portal: W13 Dagangan, W14 Tempat & jadwal, W15 Pengaturan lapak, KPT-145
//! Hentikan sesi, the merged `LAPAK_DIPERBARUI_ADMIN` notification (KPT-147) and the public photo
//! copies (AT2-25..28, U2-56).

mod support;

use app::models::{Admin, Category, Product, ProductPhoto, SellerProfile, SellerSpot, SpotSource};
use app::services::selling_sessions::{self, Simulation};
use laravel::db;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::storage;
use laravel::testing::prelude::*;

struct Lapak {
    admin: Admin,
    seller: SellerProfile,
}

async fn lapak() -> laravel::Result<Lapak> {
    storage::fake("local")?;
    storage::fake("media")?;
    support::masters().await?;
    Ok(Lapak {
        admin: support::regular_admin().await?,
        seller: support::verified_seller().await?,
    })
}

fn products(seller: &SellerProfile) -> String {
    format!("/admin/sellers/{}/products", seller.id)
}

fn spots(seller: &SellerProfile) -> String {
    format!("/admin/sellers/{}/spots", seller.id)
}

fn settings(seller: &SellerProfile) -> String {
    format!("/admin/sellers/{}/settings", seller.id)
}

async fn product(seller: &SellerProfile, name: &str) -> laravel::Result<Product> {
    create!(Product {
        seller_profile_id: seller.id,
        name: name.to_owned(),
        price: Decimal::from(15_000),
        sort_order: 1,
        is_available: true,
        track_stock: false,
    })
    .await
}

async fn spot(seller: &SellerProfile, name: &str, lat: f64, lng: f64) -> laravel::Result<SellerSpot> {
    create!(SellerSpot {
        seller_profile_id: seller.id,
        name: name.to_owned(),
        lat: format!("{lat:.7}").parse::<Decimal>().unwrap(),
        lng: format!("{lng:.7}").parse::<Decimal>().unwrap(),
        is_primary: false,
        source: SpotSource::Admin,
    })
    .await
}

async fn notifications(user_id: u64, kind: &str) -> laravel::Result<i64> {
    let user = i64::try_from(user_id).unwrap();
    Ok(
        db::query!("SELECT count(*) FROM tbr_notifications WHERE user_id = {user} AND kind = {kind}")
            .scalar::<i64>()
            .await?
            .unwrap_or(0),
    )
}

// ---------------------------------------------------------------------------------------------
// W13 Dagangan

#[laravel::test]
async fn w13_lists_the_catalog_with_its_summary_and_limits(app: Application) -> laravel::Result<()> {
    let Lapak { admin, seller } = lapak().await?;
    product(&seller, "Bakso urat").await?;

    app.get(products(&seller))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Sellers/Products")
        .equals("seller.business_name", "Bakso Pak Darto")
        .equals("seller.tabs.products", 1)
        .equals("products.0.name", "Bakso urat")
        .equals("products.0.price_label", "Rp15.000")
        .equals("summary.available", 1)
        .equals("summary.without_photo", 1)
        .equals("limits.max_products", 200)
        .equals("limits.max_photos", 5)
        .has("hide_reasons")
        .has("change_log")
        .has("notification.window_minutes");
    Ok(())
}

#[laravel::test]
async fn w13_quick_add_puts_the_product_on_top_and_audits_it(app: Application) -> laravel::Result<()> {
    let Lapak { admin, seller } = lapak().await?;
    product(&seller, "Bakso urat").await?;

    app.post(products(&seller))
        .acting_as(&admin)
        .form([("name", "  Es teh  "), ("price", "5.000"), ("unit", "gelas")])
        .await
        .assert_redirect_to(products(&seller));

    let added = Product::query()
        .filter(Product::name.eq("Es teh"))
        .first()
        .await?
        .expect("product created");
    assert!(added.is_available, "AT2-04: available by default");
    assert!(added.updated_by_admin_at.is_some(), "KPT-160 mark");
    app.get(products(&seller))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("products.0.name", "Es teh")
        .has("products.0.updated_by_admin.at");
    app.assert_database_has(
        "tbh_audit_logs",
        json!({ "action": "product.create", "subject_type": "seller_profile", "subject_id": seller.id }),
    )
    .await;
    assert_eq!(notifications(seller.user_id, "LAPAK_DIPERBARUI_ADMIN").await?, 1);
    Ok(())
}

#[laravel::test]
async fn w13_rejects_bad_fields_with_the_api_messages(app: Application) -> laravel::Result<()> {
    let Lapak { admin, seller } = lapak().await?;

    app.post(products(&seller))
        .acting_as(&admin)
        .form([("name", "A"), ("price", "50")])
        .await
        .assert_invalid_messages(&[
            ("name", "Nama dagangan 2–60 huruf."),
            ("price", "Harga Rp100 sampai Rp10.000.000."),
        ]);
    app.assert_database_count("tbm_products", 0).await;
    Ok(())
}

#[laravel::test]
async fn w13_refuses_the_201st_product(app: Application) -> laravel::Result<()> {
    let Lapak { admin, seller } = lapak().await?;
    let id = i64::try_from(seller.id).unwrap();
    db::query!(
        "INSERT INTO tbm_products (seller_profile_id, name, price, sort_order)
         SELECT {id}, 'Dagangan ' || n, 1000, n FROM generate_series(1, 200) AS n"
    )
    .insert()
    .await?;

    app.post(products(&seller))
        .acting_as(&admin)
        .form([("name", "Satu lagi"), ("price", "1000")])
        .await
        .assert_invalid_messages(&[("limit", "Dagangan sudah 200")]);
    app.assert_database_count("tbm_products", 200).await;
    Ok(())
}

#[laravel::test]
async fn w13_a_stale_panel_gets_data_berubah(app: Application) -> laravel::Result<()> {
    let Lapak { admin, seller } = lapak().await?;
    let item = product(&seller, "Bakso urat").await?;

    app.patch(format!("{}/{}", products(&seller), item.id))
        .acting_as(&admin)
        .form([
            ("name", "Bakso urat besar"),
            ("price", "16000"),
            ("updated_at", "2020-01-01T00:00:00+07:00"),
        ])
        .await
        .assert_invalid(&["updated_at"]);
    app.assert_database_has("tbm_products", json!({ "id": item.id, "name": "Bakso urat" }))
        .await;

    let current = item.updated_at.to_string();
    app.patch(format!("{}/{}", products(&seller), item.id))
        .acting_as(&admin)
        .form([
            ("name", "Bakso urat besar"),
            ("price", "16000"),
            ("updated_at", current.as_str()),
        ])
        .await
        .assert_redirect_to(products(&seller));
    app.assert_database_has("tbm_products", json!({ "id": item.id, "name": "Bakso urat besar" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn w13_availability_needs_no_version(app: Application) -> laravel::Result<()> {
    let Lapak { admin, seller } = lapak().await?;
    let item = product(&seller, "Bakso urat").await?;

    app.patch(format!("{}/{}/availability", products(&seller), item.id))
        .acting_as(&admin)
        .from(&products(&seller))
        .json(json!({ "is_available": false }))
        .await
        .assert_redirect_back();
    app.assert_database_has("tbm_products", json!({ "id": item.id, "is_available": false }))
        .await;
    app.assert_database_has("tbh_audit_logs", json!({ "action": "product.availability" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn w13_hiding_needs_a_reason_and_notifies_the_merchant(app: Application) -> laravel::Result<()> {
    let Lapak { admin, seller } = lapak().await?;
    let item = product(&seller, "Bakso urat").await?;
    let url = format!("{}/{}/visibility", products(&seller), item.id);

    app.put(&url)
        .acting_as(&admin)
        .json(json!({}))
        .await
        .assert_invalid_messages(&[("reason_code", "Pilih alasan.")]);
    app.put(&url)
        .acting_as(&admin)
        .json(json!({ "reason_code": "LAINNYA" }))
        .await
        .assert_invalid_messages(&[("note", "Tulis catatan untuk alasan Lainnya.")]);

    app.put(&url)
        .acting_as(&admin)
        .from(&products(&seller))
        .json(json!({ "reason_code": "FOTO_TIDAK_PANTAS" }))
        .await
        .assert_redirect_back();
    app.assert_database_has(
        "tbm_products",
        json!({ "id": item.id, "hidden_reason_code": "FOTO_TIDAK_PANTAS", "hidden_by_admin_id": admin.id }),
    )
    .await;
    assert_eq!(notifications(seller.user_id, "PRODUK_DISEMBUNYIKAN").await?, 1);
    assert_eq!(notifications(seller.user_id, "LAPAK_DIPERBARUI_ADMIN").await?, 0);

    app.delete(&url)
        .acting_as(&admin)
        .from(&products(&seller))
        .await
        .assert_redirect_back();
    app.assert_database_has("tbm_products", json!({ "id": item.id, "hidden_reason_code": null }))
        .await;
    app.assert_database_has("tbh_audit_logs", json!({ "action": "product.unhide" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn w13_order_must_list_every_product(app: Application) -> laravel::Result<()> {
    let Lapak { admin, seller } = lapak().await?;
    let first = product(&seller, "Bakso urat").await?;
    let second = product(&seller, "Es teh").await?;
    let url = format!("{}/order", products(&seller));

    app.put(&url)
        .acting_as(&admin)
        .from(&products(&seller))
        .follow_redirects()
        .json(json!({ "ids": [second.id] }))
        .await
        .assert_inertia()
        .flash("toast.kind", "error")
        .flash("problem.code", "DATA_BERUBAH");

    app.put(&url)
        .acting_as(&admin)
        .from(&products(&seller))
        .json(json!({ "ids": [second.id, first.id] }))
        .await
        .assert_redirect_back();
    let first = Product::find_or_fail(first.id).await?;
    let second_after = Product::find_or_fail(second.id).await?;
    assert!(second_after.sort_order < first.sort_order);
    assert_eq!(
        second_after.updated_at, second.updated_at,
        "order keeps the panels' version"
    );
    Ok(())
}

#[laravel::test]
async fn w13_photos_become_public_copies_up_to_five(app: Application) -> laravel::Result<()> {
    let Lapak { admin, seller } = lapak().await?;
    let item = product(&seller, "Bakso urat").await?;
    let url = format!("{}/{}/photos", products(&seller), item.id);

    let mut request = app.post(&url).acting_as(&admin).from(&products(&seller));
    for n in 0..5 {
        request = request.attach("photos[]", Attachment::fake_image(format!("foto{n}.png"), 1600, 1200));
    }
    request.await.assert_redirect_back();

    let paths: Vec<String> = ProductPhoto::query()
        .filter(ProductPhoto::product_id.eq(item.id))
        .order_by(ProductPhoto::sort_order)
        .get()
        .await?
        .into_iter()
        .map(|photo| photo.path)
        .collect();
    assert_eq!(paths.len(), 5);
    assert!(
        paths
            .iter()
            .all(|path| path.starts_with("media/products/") && path.ends_with("_640.jpg"))
    );
    let media = storage::disk("media")?;
    assert!(media.exists(paths[0].trim_start_matches("media/")).await?);

    app.post(&url)
        .acting_as(&admin)
        .attach("photos[]", Attachment::fake_image("lagi.png", 100, 100))
        .await
        .assert_invalid_messages(&[("limit", "Foto paling banyak 5.")]);
    Ok(())
}

#[laravel::test]
async fn w13_another_stalls_product_is_not_found(app: Application) -> laravel::Result<()> {
    let Lapak { admin, seller } = lapak().await?;
    let other = support::pending_seller().await?;
    let item = product(&other, "Sate").await?;

    app.delete(format!("{}/{}", products(&seller), item.id))
        .acting_as(&admin)
        .from(&products(&seller))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("problem.code", "TIDAK_DITEMUKAN");
    app.assert_database_has("tbm_products", json!({ "id": item.id, "deleted_at": null }))
        .await;

    app.delete(format!("{}/{}", products(&other), item.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to(products(&other));
    app.assert_database_missing("tbm_products", json!({ "id": item.id, "deleted_at": null }))
        .await;
    Ok(())
}

#[laravel::test]
async fn admin_changes_within_ten_minutes_share_one_notification(app: Application) -> laravel::Result<()> {
    let Lapak { admin, seller } = lapak().await?;

    for name in ["Bakso urat", "Es teh"] {
        app.post(products(&seller))
            .acting_as(&admin)
            .form([("name", name), ("price", "5000")])
            .await
            .assert_redirect();
    }
    app.post(spots(&seller))
        .acting_as(&admin)
        .form([("lat", "-7.7712"), ("lng", "110.3778"), ("name", "Pasar Kranggan")])
        .await
        .assert_redirect();

    assert_eq!(notifications(seller.user_id, "LAPAK_DIPERBARUI_ADMIN").await?, 1);
    let user = i64::try_from(seller.user_id).unwrap();
    let body =
        db::query!("SELECT body FROM tbr_notifications WHERE user_id = {user} AND kind = 'LAPAK_DIPERBARUI_ADMIN'")
            .scalar::<String>()
            .await?
            .unwrap();
    assert!(body.contains("dagangan") && body.contains("tempat"), "{body}");
    Ok(())
}

#[laravel::test]
async fn lapak_pages_need_an_admin_session(app: Application) -> laravel::Result<()> {
    let Lapak { seller, .. } = lapak().await?;
    for url in [products(&seller), spots(&seller), settings(&seller)] {
        app.get(&url).await.assert_redirect_to("/admin/login");
    }
    app.post(products(&seller))
        .form([("name", "Es teh"), ("price", "5000")])
        .await
        .assert_redirect_to("/admin/login");
    app.assert_database_count("tbm_products", 0).await;
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// W14 Tempat & jadwal

#[laravel::test]
async fn w14_saves_a_spot_with_its_whole_schedule(app: Application) -> laravel::Result<()> {
    let Lapak { admin, seller } = lapak().await?;

    app.post(spots(&seller))
        .acting_as(&admin)
        .form([
            ("name", "Depan SD Sinduadi"),
            ("lat", "-7.7712"),
            ("lng", "110.3778"),
            ("is_primary", "1"),
            ("schedules[0][days][]", "1"),
            ("schedules[0][days][]", "2"),
            ("schedules[0][start]", "06.00"),
            ("schedules[0][end]", "10.00"),
            ("schedules[1][days][]", "5"),
            ("schedules[1][start]", "2200"),
            ("schedules[1][end]", "02.00"),
        ])
        .await
        .assert_redirect_to(spots(&seller));

    let saved = SellerSpot::query()
        .filter(SellerSpot::name.eq("Depan SD Sinduadi"))
        .first()
        .await?
        .expect("spot created");
    assert!(saved.is_primary);
    app.assert_database_count("tbm_seller_spot_schedules", 3).await;
    app.assert_database_has("tbh_audit_logs", json!({ "action": "spot.create" }))
        .await;

    app.get(spots(&seller))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Sellers/Spots")
        .equals("spots.0.name", "Depan SD Sinduadi")
        .equals("spots.0.has_schedule", true)
        .equals("spots.0.schedules.1.crosses_midnight", true)
        .equals("limits.max_spots", 10)
        .has("mangkal_radius_m");
    Ok(())
}

#[laravel::test]
async fn w14_refuses_overlapping_rows_and_warns_across_spots(app: Application) -> laravel::Result<()> {
    let Lapak { admin, seller } = lapak().await?;

    app.post(spots(&seller))
        .acting_as(&admin)
        .form([
            ("lat", "-7.7712"),
            ("lng", "110.3778"),
            ("schedules[0][days][]", "1"),
            ("schedules[0][start]", "06.00"),
            ("schedules[0][end]", "10.00"),
            ("schedules[1][days][]", "1"),
            ("schedules[1][start]", "09.00"),
            ("schedules[1][end]", "11.00"),
        ])
        .await
        .assert_invalid(&["schedules"]);
    app.assert_database_count("tbm_seller_spots", 0).await;

    let first = spot(&seller, "Pasar Kranggan", -7.7800, 110.3700).await?;
    app.patch(format!("{}/{}", spots(&seller), first.id))
        .acting_as(&admin)
        .form([
            ("name", "Pasar Kranggan"),
            ("lat", "-7.78"),
            ("lng", "110.37"),
            ("schedules[0][days][]", "1"),
            ("schedules[0][start]", "06.00"),
            ("schedules[0][end]", "10.00"),
        ])
        .await
        .assert_redirect_to(spots(&seller));
    let bumped = SellerSpot::find_or_fail(first.id).await?;
    assert!(
        bumped.updated_at > first.updated_at,
        "saving the schedule bumps the spot"
    );

    app.post(spots(&seller))
        .acting_as(&admin)
        .follow_redirects()
        .form([
            ("name", "Depan SD"),
            ("lat", "-7.7712"),
            ("lng", "110.3778"),
            ("schedules[0][days][]", "1"),
            ("schedules[0][start]", "08.00"),
            ("schedules[0][end]", "12.00"),
        ])
        .await
        .assert_inertia()
        .flash("spot_saved.warnings.0.other_spot_name", "Pasar Kranggan");
    Ok(())
}

#[laravel::test]
async fn w14_a_full_list_refuses_without_deleting(app: Application) -> laravel::Result<()> {
    let Lapak { admin, seller } = lapak().await?;
    for n in 0..10 {
        spot(&seller, &format!("Tempat {n}"), -7.70 - f64::from(n) * 0.01, 110.30).await?;
    }

    app.post(spots(&seller))
        .acting_as(&admin)
        .form([("lat", "-7.6"), ("lng", "110.2")])
        .await
        .assert_invalid_messages(&[("limit", "Tempat sudah 10")]);
    app.assert_database_count("tbm_seller_spots", 10).await;
    app.get(spots(&seller))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has("removal_suggestion");
    Ok(())
}

#[laravel::test]
async fn w14_the_spot_in_use_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let Lapak { admin, seller } = lapak().await?;
    let here = spot(&seller, "Pasar Kranggan", -7.78, 110.37).await?;
    let other = spot(&seller, "Depan SD", -7.77, 110.38).await?;
    selling_sessions::simulate(
        seller.id,
        seller.user_id,
        &Simulation {
            spot_id: Some(here.id),
            ..Simulation::default()
        },
    )
    .await?
    .expect("session started");

    app.delete(format!("{}/{}", spots(&seller), here.id))
        .acting_as(&admin)
        .from(&spots(&seller))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("problem.code", "TEMPAT_SEDANG_DIPAKAI");
    app.assert_database_has("tbm_seller_spots", json!({ "id": here.id, "deleted_at": null }))
        .await;

    app.delete(format!("{}/{}", spots(&seller), other.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to(spots(&seller));
    app.assert_database_missing("tbm_seller_spots", json!({ "id": other.id, "deleted_at": null }))
        .await;
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// W15 Pengaturan lapak

fn settings_form<'a>(seller: &SellerProfile, category: &'a str, version: &'a str) -> Vec<(&'static str, String)> {
    let _ = seller;
    vec![
        ("business_name", "Bakso Pak Darto Asli".to_owned()),
        ("owner_name", "Darto".to_owned()),
        ("category_id", category.to_owned()),
        ("seller_type", "MANGKAL".to_owned()),
        ("delivery_enabled", "1".to_owned()),
        ("delivery_fee", "3000".to_owned()),
        ("delivery_radius_km", "2.5".to_owned()),
        ("show_contact", "1".to_owned()),
        ("timezone", "Asia/Makassar".to_owned()),
        ("timezone_source", "ADMIN".to_owned()),
        ("updated_at", version.to_owned()),
    ]
}

#[laravel::test]
async fn w15_saves_identity_and_settings_with_audit(app: Application) -> laravel::Result<()> {
    let Lapak { admin, seller } = lapak().await?;
    let category = seller.category_id.to_string();
    let version = seller.settings_updated_at.to_string();

    app.get(settings(&seller))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Sellers/Settings")
        .equals("settings.business_name", "Bakso Pak Darto")
        .has("settings.delivery_radius_default_km")
        .has("categories");

    app.patch(settings(&seller))
        .acting_as(&admin)
        .form(settings_form(&seller, &category, &version))
        .await
        .assert_redirect_to(settings(&seller));

    app.assert_database_has(
        "tbm_seller_profiles",
        json!({
            "id": seller.id,
            "business_name": "Bakso Pak Darto Asli",
            "seller_type": "MANGKAL",
            "delivery_enabled": true,
            "timezone": "Asia/Makassar",
            "timezone_source": "ADMIN",
            "verification_status": "TERVERIFIKASI",
        }),
    )
    .await;
    app.assert_database_has("tbm_users", json!({ "id": seller.user_id, "name": "Darto" }))
        .await;
    app.assert_database_has("tbh_audit_logs", json!({ "action": "seller.profile_update" }))
        .await;
    app.assert_database_has("tbh_audit_logs", json!({ "action": "seller.settings_update" }))
        .await;

    // A second save with the old version is refused (optimistic lock).
    app.patch(settings(&seller))
        .acting_as(&admin)
        .form(settings_form(&seller, &category, &version))
        .await
        .assert_invalid(&["updated_at"]);
    Ok(())
}

#[laravel::test]
async fn w15_checks_fee_radius_and_inactive_categories(app: Application) -> laravel::Result<()> {
    let Lapak { admin, seller } = lapak().await?;
    let inactive = create!(Category::factory() { is_active: false }).await?;
    let category = inactive.id.to_string();
    let version = seller.settings_updated_at.to_string();
    let mut form = settings_form(&seller, &category, &version);
    for (field, value) in &mut form {
        match *field {
            "delivery_fee" => *value = "60000".to_owned(),
            "delivery_radius_km" => *value = "0.7".to_owned(),
            _ => {}
        }
    }

    app.patch(settings(&seller))
        .acting_as(&admin)
        .form(form)
        .await
        .assert_invalid_messages(&[
            ("category_id", "Kategori ini sudah tidak aktif. Pilih kategori lain."),
            ("delivery_fee", "Ongkir Rp0–Rp50.000."),
            ("delivery_radius_km", "Radius 0,5–10 km, kelipatan 0,5."),
        ]);
    Ok(())
}

#[laravel::test]
async fn w15_back_to_automatic_zone_keeps_the_zone(app: Application) -> laravel::Result<()> {
    let Lapak { admin, seller } = lapak().await?;
    let category = seller.category_id.to_string();
    let version = seller.settings_updated_at.to_string();
    let mut form = settings_form(&seller, &category, &version);
    for (field, value) in &mut form {
        if *field == "timezone_source" {
            *value = "OTOMATIS".to_owned();
        }
    }

    app.patch(settings(&seller))
        .acting_as(&admin)
        .form(form)
        .await
        .assert_redirect_to(settings(&seller));
    app.assert_database_has(
        "tbm_seller_profiles",
        json!({ "id": seller.id, "timezone": "Asia/Jakarta", "timezone_source": "OTOMATIS" }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn w15_a_new_stall_photo_gets_public_copies(app: Application) -> laravel::Result<()> {
    let Lapak { admin, seller } = lapak().await?;
    let category = seller.category_id.to_string();
    let version = seller.settings_updated_at.to_string();

    app.patch(settings(&seller))
        .acting_as(&admin)
        .attach("stall_photo", Attachment::fake_image("gerobak.png", 1600, 1200))
        .form(settings_form(&seller, &category, &version))
        .await
        .assert_redirect_to(settings(&seller));

    let saved = SellerProfile::find_or_fail(seller.id).await?;
    assert_ne!(saved.stall_photo_path, seller.stall_photo_path);
    assert!(saved.stall_photo_path.starts_with("sellers/stall/"));
    let public = saved.stall_photo_public_path.expect("640 px copy");
    let thumb = saved.stall_photo_thumb_path.expect("160 px copy");
    assert!(public.starts_with("media/stall/") && public.ends_with("_640.jpg"));
    assert!(thumb.ends_with("_160.jpg"));
    assert!(
        storage::disk("media")?
            .exists(public.trim_start_matches("media/"))
            .await?
    );
    assert!(storage::disk("local")?.exists(&saved.stall_photo_path).await?);
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// W05 session card, KPT-145 Hentikan sesi, W02/W03

#[laravel::test]
async fn an_admin_stops_a_running_session(app: Application) -> laravel::Result<()> {
    let Lapak { admin, seller } = lapak().await?;
    selling_sessions::simulate(seller.id, seller.user_id, &Simulation::default())
        .await?
        .expect("session started");
    let show = format!("/admin/sellers/{}", seller.id);

    app.get(&show)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("session.selling_status", "BERJUALAN")
        .equals("session.selling_mode", "KELILING")
        .equals("session.visible_to_buyers", true)
        .equals("lapak.selling.status", "BERJUALAN")
        .has("products_summary.label")
        .has("spots_summary.total");

    app.delete(format!("/admin/sellers/{}/session", seller.id))
        .acting_as(&admin)
        .from(&show)
        .json(json!({ "note": "Ditelepon, sudah pulang" }))
        .await
        .assert_redirect_back();

    app.assert_database_has(
        "tbr_selling_sessions",
        json!({ "seller_profile_id": seller.id, "end_reason": "ADMIN_HENTIKAN", "ended_by_type": "ADMIN", "ended_by_id": admin.id }),
    )
    .await;
    app.assert_database_missing("tbr_seller_live_positions", json!({ "seller_profile_id": seller.id }))
        .await;
    app.assert_database_has(
        "tbm_seller_profiles",
        json!({ "id": seller.id, "selling_status": "OFFLINE", "verification_status": "TERVERIFIKASI" }),
    )
    .await;
    app.assert_database_has("tbh_audit_logs", json!({ "action": "session.admin_stop" }))
        .await;
    assert_eq!(notifications(seller.user_id, "SESI_DIHENTIKAN_ADMIN").await?, 1);

    app.get(&show)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("session", json!(null))
        .equals("recent_sessions.0.end_reason", "ADMIN_HENTIKAN");

    app.delete(format!("/admin/sellers/{}/session", seller.id))
        .acting_as(&admin)
        .from(&show)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("problem.code", "SESI_TIDAK_AKTIF")
        .flash("toast.kind", "info");
    Ok(())
}

#[laravel::test]
async fn deactivating_a_stall_ends_its_session(app: Application) -> laravel::Result<()> {
    let Lapak { admin, seller } = lapak().await?;
    selling_sessions::simulate(seller.id, seller.user_id, &Simulation::default())
        .await?
        .expect("session started");

    app.post(format!("/admin/sellers/{}/deactivate", seller.id))
        .acting_as(&admin)
        .json(json!({ "reason_code": "MELANGGAR_ATURAN" }))
        .await
        .assert_redirect();
    app.assert_database_has(
        "tbr_selling_sessions",
        json!({ "seller_profile_id": seller.id, "end_reason": "ADMIN_NONAKTIF" }),
    )
    .await;
    app.assert_database_missing("tbr_seller_live_positions", json!({ "seller_profile_id": seller.id }))
        .await;
    Ok(())
}

#[laravel::test]
async fn w02_and_w03_show_who_is_selling(app: Application) -> laravel::Result<()> {
    let Lapak { admin, seller } = lapak().await?;
    let idle = support::verified_seller().await?;
    selling_sessions::simulate(seller.id, seller.user_id, &Simulation::default())
        .await?
        .expect("session started");

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("selling.total", 1)
        .equals("selling.keliling", 1)
        .equals("no_products", 2)
        .equals("pins.0.seller_id", seller.id)
        .equals("rings.active_sellers", 50);

    app.get("/admin/sellers?selling=aktif")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("selling_count", 1)
        .equals("sellers.data.0.id", seller.id)
        .equals("sellers.data.0.selling_mode", "KELILING")
        .equals("sellers.data.0.product_count", 0)
        .missing("sellers.data.1");

    product(&seller, "Bakso urat").await?;
    app.get("/admin/sellers?products=kosong")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("sellers.data.0.id", idle.id)
        .missing("sellers.data.1");
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Public copies: E30/E31 and U2-56

async fn listed_with_copies(app: &Application, seller: &SellerProfile) -> laravel::Result<SellerSpot> {
    let _ = app;
    let here = spot(seller, "Pasar Kranggan", -7.7712, 110.3778).await?;
    let (profile, spot_id) = (i64::try_from(seller.id).unwrap(), i64::try_from(here.id).unwrap());
    db::query!(
        "UPDATE tbm_seller_profiles
         SET stall_photo_public_path = 'media/stall/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa_640.jpg',
             stall_photo_thumb_path = 'media/stall/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa_160.jpg'
         WHERE id = {profile}"
    )
    .update()
    .await?;
    db::query!(
        "UPDATE tbm_seller_spots
         SET photo_public_path = 'media/spots/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb_640.jpg',
             photo_thumb_path = 'media/spots/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb_160.jpg',
             photo_path = 'sellers/spot/rahasia.jpg'
         WHERE id = {spot_id}"
    )
    .update()
    .await?;
    Ok(here)
}

macro_rules! from_app {
    ($request:expr) => {
        $request
            .header("accept", "application/json")
            .header("x-app-id", "CUSTOMER")
            .header("x-app-version", "1.0.0")
            .header("x-app-platform", "android")
            .header("x-timezone", "Asia/Jakarta")
            .header("x-install-id", "3f2504e0-4f89-41d3-9a0c-0305e82c3301")
    };
}

#[laravel::test]
async fn e30_and_e31_use_only_the_public_copies(app: Application) -> laravel::Result<()> {
    let Lapak { seller, .. } = lapak().await?;
    listed_with_copies(&app, &seller).await?;

    let detail = from_app!(app.get(format!("/api/v1/sellers/{}?lat=-7.7712&lng=110.3778", seller.id))).await;
    detail.assert_ok();
    let data = &detail.json()["data"];
    assert!(
        data["stall_photo_url"]
            .as_str()
            .unwrap()
            .ends_with("/media/stall/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa_640.jpg")
    );
    assert!(data["spots"][0]["photo_url"].as_str().unwrap().ends_with("_640.jpg"));
    assert!(data["spots"][0]["distance_m"].as_u64().is_some());

    let nearby = from_app!(app.get("/api/v1/sellers/nearby?lat=-7.7712&lng=110.3778")).await;
    nearby.assert_ok();
    assert!(
        nearby.json()["data"][0]["stall_photo_url"]
            .as_str()
            .unwrap()
            .ends_with("_160.jpg")
    );

    // U2-56: no private path ever reaches the buyer app.
    for text in [detail.text(), nearby.text()] {
        assert!(!text.contains("sellers/"), "private path leaked: {text}");
    }
    Ok(())
}

#[laravel::test]
async fn u2_56_private_files_are_never_served_publicly(app: Application) -> laravel::Result<()> {
    let Lapak { seller, .. } = lapak().await?;
    storage::disk("local")?
        .put(&seller.stall_photo_path, b"rahasia".to_vec())
        .await?;

    for url in [
        format!("/media/{}", seller.stall_photo_path),
        format!("/storage/{}", seller.stall_photo_path),
        format!("/storage/private/{}", seller.stall_photo_path),
        format!("/media/../private/{}", seller.stall_photo_path),
        "/storage/sellers/ktp/uji.jpg".to_owned(),
    ] {
        let response = app.get(&url).await;
        assert!(!response.text().contains("rahasia"), "{url} served a private file");
        response.assert_client_error();
    }
    Ok(())
}

#[laravel::test]
async fn media_buat_salinan_is_idempotent(app: Application) -> laravel::Result<()> {
    let Lapak { seller, .. } = lapak().await?;
    let mut png = Vec::new();
    image::DynamicImage::new_rgb8(800, 600)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    storage::disk("local")?.put(&seller.stall_photo_path, png).await?;

    app.command("media:buat-salinan").await.assert_successful();
    let saved = SellerProfile::find_or_fail(seller.id).await?;
    let public = saved.stall_photo_public_path.clone().expect("copy made");

    app.command("media:buat-salinan").await.assert_successful();
    let again = SellerProfile::find_or_fail(seller.id).await?;
    assert_eq!(again.stall_photo_public_path, Some(public));
    assert_eq!(again.stall_photo_path, seller.stall_photo_path, "stall originals stay");
    Ok(())
}

#[laravel::test]
async fn w15_a_session_ending_is_not_a_settings_conflict(app: Application) -> laravel::Result<()> {
    let Lapak { admin, seller } = lapak().await?;
    let category = seller.category_id.to_string();
    selling_sessions::simulate(seller.id, seller.user_id, &Simulation::default())
        .await?
        .expect("session started");
    // The form is loaded while the merchant is selling…
    let loaded = SellerProfile::find_or_fail(seller.id).await?;
    let version = loaded.settings_updated_at.to_string();

    // …then the session ends (KPT-145), which touches the stall row.
    app.delete(format!("/admin/sellers/{}/session", seller.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    let after_stop = SellerProfile::find_or_fail(seller.id).await?;
    assert_eq!(after_stop.settings_updated_at, loaded.settings_updated_at);

    app.patch(settings(&seller))
        .acting_as(&admin)
        .form(settings_form(&seller, &category, &version))
        .await
        .assert_redirect_to(settings(&seller));
    let saved = SellerProfile::find_or_fail(seller.id).await?;
    assert!(saved.settings_updated_at > loaded.settings_updated_at);
    assert_eq!(saved.business_name, "Bakso Pak Darto Asli");
    Ok(())
}

#[laravel::test]
async fn e31_shows_spot_schedules_with_today_first(app: Application) -> laravel::Result<()> {
    let Lapak { seller, .. } = lapak().await?;
    let primary = spot(&seller, "Pasar Kranggan", -7.7712, 110.3778).await?;
    let evening = spot(&seller, "Depan SD", -7.7720, 110.3790).await?;
    let (p, e) = (i64::try_from(primary.id).unwrap(), i64::try_from(evening.id).unwrap());
    db::query!("UPDATE tbm_seller_spots SET is_primary = true WHERE id = {p}")
        .update()
        .await?;
    db::query!(
        "INSERT INTO tbm_seller_spot_schedules (seller_spot_id, day_of_week, start_time, end_time)
         SELECT {e}, d, '22:00', '02:00' FROM generate_series(1, 7) AS d"
    )
    .insert()
    .await?;

    let response = from_app!(app.get(format!("/api/v1/sellers/{}", seller.id))).await;
    response.assert_ok();
    let spots = response.json()["data"]["spots"].clone();
    assert_eq!(
        spots[0]["name"], "Depan SD",
        "a schedule today comes before the primary spot"
    );
    assert_eq!(spots[0]["is_today"], true);
    assert_eq!(spots[0]["schedule_label"], "Setiap hari 22.00–02.00");
    assert_eq!(
        spots[0]["schedules"],
        json!([{
            "days": [1, 2, 3, 4, 5, 6, 7],
            "days_label": "Setiap hari",
            "start": "22:00",
            "end": "02:00",
            "hours_label": "22.00–02.00",
            "crosses_midnight": true,
        }])
    );
    assert_eq!(spots[1]["name"], "Pasar Kranggan");
    assert_eq!(spots[1]["schedules"], json!([]));
    assert_eq!(spots[1]["schedule_label"], "Jadwal tidak tetap");
    assert_eq!(spots[1]["is_today"], false);
    Ok(())
}

#[laravel::test]
async fn w02_activity_names_lapak_changes_in_everyday_words(app: Application) -> laravel::Result<()> {
    let Lapak { admin, seller } = lapak().await?;
    let item = product(&seller, "Bakso urat").await?;

    app.post(products(&seller))
        .acting_as(&admin)
        .form([("name", "Es teh"), ("price", "5000")])
        .await
        .assert_redirect();
    // Tersedia/Habis stays off the card (too frequent).
    app.patch(format!("{}/{}/availability", products(&seller), item.id))
        .acting_as(&admin)
        .json(json!({ "is_available": false }))
        .await
        .assert_redirect();

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("activity.0.action", "product.create")
        .equals("activity.0.label", "Dagangan ditambahkan")
        .equals("activity.0.tone", "hijau")
        .equals("activity.0.business_name", "Bakso Pak Darto")
        .satisfies("activity.0.summary", |summary: String| {
            summary.starts_with("Menambah dagangan Es teh")
        })
        .missing("activity.1");
    Ok(())
}
