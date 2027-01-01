mod support;

use app::domain::phone::Phone;
use app::models::{Category, SellerProfile, SellerTimezone, SellerType, TimezoneSource, User};
use app::services::sellers::{self, NewSeller, PhoneOwner};
use laravel::http::client::Attachment;
use laravel::numeric::Decimal;
use laravel::storage;
use laravel::testing::prelude::*;

async fn category_id() -> laravel::Result<String> {
    Ok(Category::factory().create().await?.id.to_string())
}

#[laravel::test]
async fn an_admin_registers_a_verified_seller(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    storage::fake("media")?;
    support::masters().await?;
    let admin = support::regular_admin().await?;
    let category = category_id().await?;

    let response = app
        .post("/admin/sellers")
        .acting_as(&admin)
        .attach("stall_photo", Attachment::fake_image("gerobak.png", 640, 480))
        .form([
            ("phone", "0812 3456 7890"),
            ("owner_name", "Darto"),
            ("business_name", "Bakso Pak Darto"),
            ("category_id", category.as_str()),
            ("seller_type", "KELILING"),
            ("timezone", "Asia/Jakarta"),
            ("show_contact", "on"),
        ])
        .await;
    response.assert_redirect();

    let profile = SellerProfile::query()
        .filter(SellerProfile::business_name.eq("Bakso Pak Darto"))
        .first()
        .await?
        .expect("profile created");
    response.assert_redirect_to(format!("/admin/sellers/{}/registered", profile.id));
    disk.assert_exists(&profile.stall_photo_path).await;
    assert!(profile.ktp_photo_path.is_none());

    app.assert_database_has("tbm_users", json!({ "id": profile.user_id, "phone": "+6281234567890" }))
        .await;
    app.assert_database_has(
        "tbm_seller_profiles",
        json!({
            "id": profile.id,
            "registration_channel": "ADMIN",
            "verification_status": "TERVERIFIKASI",
            "created_by_admin_id": admin.id,
            "show_contact": true,
            "timezone_source": "OTOMATIS",
        }),
    )
    .await;
    app.assert_database_has(
        "tbh_seller_verification_histories",
        json!({ "seller_profile_id": profile.id, "transition_code": "V1" }),
    )
    .await;

    app.get(format!("/admin/sellers/{}/registered", profile.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Sellers/Registered")
        .equals("seller.has_ktp", false)
        .satisfies("seller.whatsapp.url", |url: String| {
            url.starts_with("https://wa.me/6281234567890?text=")
        });
    Ok(())
}

#[laravel::test]
async fn a_manual_timezone_is_recorded_as_set_by_admin(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    storage::fake("media")?;
    let admin = support::regular_admin().await?;
    let category = category_id().await?;

    app.post("/admin/sellers")
        .acting_as(&admin)
        .attach("stall_photo", Attachment::fake_image("gerobak.png", 320, 240))
        .attach("ktp_photo", Attachment::fake_image("ktp.png", 320, 200))
        .form([
            ("phone", "081122334455"),
            ("owner_name", "Ical Rahman"),
            ("business_name", "Pisang Epe Daeng Ical"),
            ("category_id", category.as_str()),
            ("seller_type", "MANGKAL"),
            ("timezone", "Asia/Makassar"),
            ("timezone_manual", "on"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has(
        "tbm_seller_profiles",
        json!({ "business_name": "Pisang Epe Daeng Ical", "timezone": "Asia/Makassar", "timezone_source": "ADMIN" }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn registration_validates_the_required_fields(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    storage::fake("media")?;
    let admin = support::regular_admin().await?;

    app.post("/admin/sellers")
        .acting_as(&admin)
        .from("/admin/sellers/create")
        .form([
            ("phone", "0812-345"),
            ("owner_name", "D"),
            ("business_name", "Bakso"),
            ("category_id", "999999"),
            ("seller_type", "KELILING"),
            ("timezone", "Asia/Jakarta"),
        ])
        .await
        .assert_invalid(&["stall_photo"]);

    app.post("/admin/sellers")
        .acting_as(&admin)
        .from("/admin/sellers/create")
        .attach("stall_photo", Attachment::fake_image("gerobak.png", 320, 240))
        .form([
            ("phone", "0812-345"),
            ("owner_name", "D"),
            ("business_name", "Bakso"),
            ("category_id", "999999"),
            ("seller_type", "KELILING"),
            ("timezone", "Asia/Jakarta"),
        ])
        .await
        .assert_invalid(&["phone", "owner_name", "category_id"]);

    app.assert_database_count("tbm_seller_profiles", 0).await;
    Ok(())
}

#[laravel::test]
async fn a_number_that_already_sells_cannot_register_again(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    storage::fake("media")?;
    let admin = support::regular_admin().await?;
    let seller = support::verified_seller().await?;
    let owner = User::find_or_fail(seller.user_id).await?;
    let category = category_id().await?;

    app.get(format!(
        "/admin/sellers/phone-check?phone={}",
        owner.phone.replace('+', "%2B")
    ))
    .acting_as(&admin)
    .await
    .assert_ok()
    .assert_json_path("registrable", false)
    .assert_json_path("level", "error");

    app.post("/admin/sellers")
        .acting_as(&admin)
        .from("/admin/sellers/create")
        .attach("stall_photo", Attachment::fake_image("gerobak.png", 320, 240))
        .form([
            ("phone", owner.phone.as_str()),
            ("owner_name", "Darto Kedua"),
            ("business_name", "Bakso Kedua"),
            ("category_id", category.as_str()),
            ("seller_type", "KELILING"),
            ("timezone", "Asia/Jakarta"),
        ])
        .await
        .assert_invalid(&["phone"]);

    app.assert_database_count("tbm_seller_profiles", 1).await;
    Ok(())
}

#[laravel::test]
async fn a_buyer_number_becomes_a_seller_on_the_same_account(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    storage::fake("media")?;
    let admin = support::regular_admin().await?;
    let buyer = User::factory().create().await?;
    let category = category_id().await?;

    app.get(format!(
        "/admin/sellers/phone-check?phone={}",
        buyer.phone.replace('+', "%2B")
    ))
    .acting_as(&admin)
    .await
    .assert_json_path("level", "info")
    .assert_json_path("registrable", true);

    app.post("/admin/sellers")
        .acting_as(&admin)
        .attach("stall_photo", Attachment::fake_image("gerobak.png", 320, 240))
        .form([
            ("phone", buyer.phone.as_str()),
            ("owner_name", "Rina"),
            ("business_name", "Seblak Teh Rina"),
            ("category_id", category.as_str()),
            ("seller_type", "KELILING"),
            ("timezone", "Asia/Jakarta"),
        ])
        .await
        .assert_redirect();

    app.assert_database_count("tbm_users", 1).await;
    app.assert_database_has("tbm_seller_profiles", json!({ "user_id": buyer.id }))
        .await;
    Ok(())
}

#[laravel::test]
async fn viewing_a_ktp_is_audited_and_uses_a_signed_url(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    storage::fake("media")?;
    disk.put("sellers/ktp/uji.jpg", b"ktp-bytes".to_vec()).await?;
    let admin = support::regular_admin().await?;
    let seller = support::pending_seller().await?;

    app.get(format!("/admin/sellers/{}/ktp", seller.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    let page = app
        .post(format!("/admin/sellers/{}/ktp", seller.id))
        .acting_as(&admin)
        .from(&format!("/admin/sellers/{}", seller.id))
        .follow_redirects()
        .await;
    page.assert_inertia().has_flash("ktp_url.url");
    app.assert_database_has(
        "tbh_audit_logs",
        json!({ "action": "seller.ktp_viewed", "subject_type": "seller_profile", "subject_id": seller.id, "actor_id": admin.id }),
    )
    .await;

    let inertia = page.assert_inertia();
    let url = inertia.page().flash["ktp_url"]["url"]
        .as_str()
        .expect("signed url")
        .to_owned();
    app.get(&url).acting_as(&admin).await.assert_ok();
    app.get(&url).await.assert_redirect_to("/admin/login");
    Ok(())
}

#[laravel::test]
async fn opening_the_whatsapp_link_is_audited(app: Application) -> laravel::Result<()> {
    let admin = support::regular_admin().await?;
    let seller = support::verified_seller().await?;

    app.post(format!("/admin/sellers/{}/whatsapp", seller.id))
        .acting_as(&admin)
        .from(&format!("/admin/sellers/{}", seller.id))
        .await
        .assert_redirect_back();

    app.assert_database_has(
        "tbh_audit_logs",
        json!({ "action": "seller.whatsapp_link_opened", "subject_id": seller.id }),
    )
    .await;
    Ok(())
}

fn new_seller(phone: &str, category_id: u64) -> NewSeller {
    NewSeller {
        phone: Phone::parse(phone).expect("valid phone"),
        owner_name: "Darto".to_owned(),
        business_name: "Bakso Pak Darto".to_owned(),
        category_id,
        seller_type: SellerType::Keliling,
        stall_photo_path: "sellers/stall/uji.jpg".to_owned(),
        ktp_photo_path: None,
        spot: None,
        delivery_enabled: false,
        delivery_fee: Decimal::from(0),
        delivery_radius_km: None,
        timezone: SellerTimezone::Wib,
        timezone_source: TimezoneSource::Otomatis,
        show_contact: true,
    }
}

#[laravel::test]
async fn two_admins_registering_one_number_at_once_get_a_clear_refusal(app: Application) -> laravel::Result<()> {
    let first = support::regular_admin().await?;
    let second = support::regular_admin().await?;
    let category = Category::factory().create().await?;

    let (a, b) = tokio::join!(
        sellers::register_by_admin(new_seller("081299990000", category.id), first.id, None),
        sellers::register_by_admin(new_seller("081299990000", category.id), second.id, None),
    );
    let results = [a?, b?];

    assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
    assert!(
        results
            .iter()
            .any(|result| matches!(result, Err(PhoneOwner::Seller { .. })))
    );
    app.assert_database_count("tbm_seller_profiles", 1).await;
    Ok(())
}

async fn register_with_delivery(
    app: &Application,
    phone: &str,
    radius: Option<&str>,
) -> laravel::Result<SellerProfile> {
    let admin = support::regular_admin().await?;
    let category = category_id().await?;
    let business = format!("Siomay {phone}");
    let mut fields = vec![
        ("phone", phone),
        ("owner_name", "Ujang"),
        ("business_name", business.as_str()),
        ("category_id", category.as_str()),
        ("seller_type", "KELILING"),
        ("timezone", "Asia/Jakarta"),
        ("delivery_enabled", "on"),
    ];
    if let Some(radius) = radius {
        fields.push(("delivery_radius_km", radius));
    }
    app.post("/admin/sellers")
        .acting_as(&admin)
        .attach("stall_photo", Attachment::fake_image("gerobak.png", 320, 240))
        .form(fields)
        .await
        .assert_redirect();
    Ok(SellerProfile::query()
        .filter(SellerProfile::business_name.eq(&business))
        .first()
        .await?
        .expect("profile created"))
}

#[laravel::test]
async fn bug_002_delivery_without_a_radius_follows_the_parameter(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    storage::fake("media")?;
    support::masters().await?;

    let profile = register_with_delivery(&app, "081211112222", None).await?;
    assert!(profile.delivery_enabled);
    assert_eq!(profile.delivery_fee, Decimal::from(0));
    assert_eq!(
        profile.delivery_radius_km, None,
        "U25: null = pesanan.radius_antar_default_km"
    );

    let profile = register_with_delivery(&app, "081233334444", Some("1.5")).await?;
    assert_eq!(
        profile.delivery_radius_km.map(|radius| radius.to_string()).as_deref(),
        Some("1.5")
    );
    Ok(())
}

#[test]
fn bug_005_the_whatsapp_message_reads_well_without_an_admin_contact() {
    let phone = Phone::parse("081234567890").unwrap();
    let url = "https://play.google.com/store/apps/details?id=id.kakilima.merchant";

    let message = sellers::whatsapp_message("Darto", "Bakso Pak Darto", &phone, url, None);
    assert!(
        message.ends_with("termasuk Admin.\nButuh bantuan? Balas pesan ini."),
        "{message}"
    );
    assert!(!message.contains("Admin -"));

    let invalid = sellers::whatsapp_message("Darto", "Bakso Pak Darto", &phone, url, Some(""));
    assert_eq!(invalid, message);

    let with_contact = sellers::whatsapp_message("Darto", "Bakso Pak Darto", &phone, url, Some("+6281100000000"));
    assert!(
        with_contact.ends_with("Butuh bantuan? WhatsApp Admin 0811-0000-0000."),
        "{with_contact}"
    );
}
