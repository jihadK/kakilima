use app::models::{Admin, AdminRole, Category, User};
use app::seeders;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_app_role_has_no_superuser_powers(_app: Application) -> laravel::Result<()> {
    let role = db::query!(
        "SELECT rolsuper, rolcreatedb, rolcreaterole, rolreplication, rolbypassrls
         FROM pg_roles WHERE rolname = 'kakilima_app'"
    )
    .select_one()
    .await?;

    let Some(role) = role else {
        assert!(
            std::env::var_os("CI").is_some(),
            "role kakilima_app tidak ada; jalankan docker/postgres-init (PLAN-01 D04)"
        );
        return Ok(());
    };

    for power in [
        "rolsuper",
        "rolcreatedb",
        "rolcreaterole",
        "rolreplication",
        "rolbypassrls",
    ] {
        let granted: bool = role.try_get(power)?;
        assert!(!granted, "kakilima_app tidak boleh punya {power}");
    }

    let server_roles: i64 = db::query!(
        "SELECT count(*) FROM pg_auth_members m
         JOIN pg_roles r ON r.oid = m.roleid
         JOIN pg_roles u ON u.oid = m.member
         WHERE u.rolname = 'kakilima_app'
           AND r.rolname IN ('pg_execute_server_program', 'pg_read_server_files',
                             'pg_write_server_files', 'pg_read_all_data', 'pg_write_all_data')"
    )
    .select_one()
    .await?
    .expect("count row")
    .try_get(0)?;
    assert_eq!(
        server_roles, 0,
        "kakilima_app tidak boleh anggota role server berbahaya"
    );

    let public_can_connect: bool = db::query!(
        "SELECT EXISTS (
             SELECT 1 FROM pg_database d, aclexplode(coalesce(d.datacl, acldefault('d', d.datdba))) a
             WHERE d.datname = 'kakilima' AND a.grantee = 0 AND a.privilege_type = 'CONNECT'
         )"
    )
    .select_one()
    .await?
    .expect("exists row")
    .try_get(0)?;
    assert!(
        !public_can_connect,
        "CONNECT ke database kakilima harus dicabut dari PUBLIC"
    );

    Ok(())
}

#[laravel::test]
async fn a_phone_number_belongs_to_one_account(_app: Application) -> laravel::Result<()> {
    create!(User {
        phone: "+6281234567890"
    })
    .await?;

    let duplicate = create!(User {
        phone: "+6281234567890"
    })
    .await;

    assert!(duplicate.is_err(), "nomor HP ganda harus ditolak");

    Ok(())
}

#[laravel::test]
async fn a_closed_account_frees_its_phone_number(_app: Application) -> laravel::Result<()> {
    let phone = "+6281234567891";
    create!(User {
        phone,
        deleted_at: laravel::now()
    })
    .await?;

    create!(User { phone }).await?;

    Ok(())
}

#[laravel::test]
async fn phone_numbers_must_be_e164(_app: Application) -> laravel::Result<()> {
    let local_format = create!(User { phone: "081234567890" }).await;

    assert!(local_format.is_err());

    Ok(())
}

#[laravel::test]
async fn a_seller_profile_needs_an_existing_account(_app: Application) -> laravel::Result<()> {
    let category = Category::factory().create().await?;
    let missing_user: i64 = 999_999_999;

    let orphan = db::query!(
        "INSERT INTO tbm_seller_profiles (
             user_id, business_name, category_id, seller_type, stall_photo_path,
             registration_channel, verification_status
         ) VALUES ({missing_user}, 'Bakso Pak Darto', {category.id}, 'KELILING', 'lapak.jpg',
                   'ADMIN', 'TERVERIFIKASI')"
    )
    .insert()
    .await;

    assert!(orphan.is_err(), "FK ke tbm_users harus menolak akun yang tidak ada");

    Ok(())
}

#[laravel::test]
async fn self_registration_requires_a_ktp_photo(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = Category::factory().create().await?;

    let without_ktp = db::query!(
        "INSERT INTO tbm_seller_profiles (
             user_id, business_name, category_id, seller_type, stall_photo_path,
             registration_channel, verification_status, submitted_at
         ) VALUES ({user.id}, 'Seblak Teh Ani', {category.id}, 'MANGKAL', 'lapak.jpg',
                   'MANDIRI', 'MENUNGGU_VERIFIKASI', now())"
    )
    .insert()
    .await;

    assert!(without_ktp.is_err());

    Ok(())
}

#[laravel::test]
async fn verification_status_only_accepts_status_flow_values(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = Category::factory().create().await?;

    let unknown = db::query!(
        "INSERT INTO tbm_seller_profiles (
             user_id, business_name, category_id, seller_type, stall_photo_path,
             registration_channel, verification_status
         ) VALUES ({user.id}, 'Sate Madura', {category.id}, 'KELILING', 'lapak.jpg',
                   'ADMIN', 'AKTIF')"
    )
    .insert()
    .await;

    assert!(unknown.is_err());

    Ok(())
}

#[laravel::test]
async fn delivery_fees_cannot_be_negative(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = Category::factory().create().await?;

    let negative = db::query!(
        "INSERT INTO tbm_seller_profiles (
             user_id, business_name, category_id, seller_type, stall_photo_path,
             registration_channel, verification_status, delivery_fee
         ) VALUES ({user.id}, 'Es Doger', {category.id}, 'KELILING', 'lapak.jpg',
                   'ADMIN', 'TERVERIFIKASI', -1000)"
    )
    .insert()
    .await;

    assert!(negative.is_err());

    Ok(())
}

#[laravel::test]
async fn setting_history_is_append_only(_app: Application) -> laravel::Result<()> {
    let admin = create!(Admin::factory() { role: AdminRole::SuperAdmin }).await?;
    let setting_id: i64 = db::query!(
        "INSERT INTO tbs_settings (code, setting_group, label, value_type, value, default_value)
         VALUES ('lokasi.uji_coba', 'lokasi', 'Uji', 'INT', '1', '1') RETURNING id"
    )
    .insert_returning_id()
    .await?
    .expect("setting id");

    db::query!(
        "INSERT INTO tbh_setting_histories (setting_id, old_value, new_value, reason, admin_id)
         VALUES ({setting_id}, '1', '2', 'uji', {admin.id})"
    )
    .insert()
    .await?;

    let rewrite = db::query!("UPDATE tbh_setting_histories SET reason = 'ubah'")
        .update()
        .await;

    assert!(rewrite.is_err(), "riwayat parameter tidak boleh diubah");

    Ok(())
}

fn app_with_admin_seed() -> Application {
    app::testing::configure()
        .with_envs([
            ("ADMIN_SEED_NAME", "Admin Uji"),
            ("ADMIN_SEED_EMAIL", "Admin.Uji@example.test"),
            ("ADMIN_SEED_PASSWORD", "sandi-uji-lokal-123"),
            ("KONTAK_WA_ADMIN", "+628110000000"),
        ])
        .create()
}

#[laravel::test(app = app_with_admin_seed)]
async fn the_master_seeders_can_run_twice(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    seeders::categories().await?;
    seeders::reason_options().await?;
    seeders::settings().await?;
    seeders::admins().await?;

    app.assert_database_count("tbm_categories", 20).await;
    app.assert_database_count("tbm_reason_options", 24).await;
    app.assert_database_count("tbs_settings", 39).await;
    app.assert_database_count("tbm_admins", 1).await;
    app.assert_database_has(
        "tbm_admins",
        json!({
            "email": "admin.uji@example.test",
            "role": "SUPER_ADMIN",
            "must_change_password": true,
        }),
    )
    .await;
    app.assert_database_has(
        "tbs_settings",
        json!({ "code": "lokasi.mangkal_radius_m", "is_public": true }),
    )
    .await;

    Ok(())
}

#[laravel::test(app = app_with_admin_seed)]
async fn the_settings_seeder_keeps_values_changed_by_an_admin(app: Application) -> laravel::Result<()> {
    app.seed(seeders::settings).await;
    db::query!("UPDATE tbs_settings SET value = '20' WHERE code = 'pesanan.batas_respons_menit'")
        .update()
        .await?;

    seeders::settings().await?;

    let value: serde_json::Value =
        db::query!("SELECT value FROM tbs_settings WHERE code = 'pesanan.batas_respons_menit'")
            .select_one()
            .await?
            .expect("setting row")
            .try_get("value")?;
    assert_eq!(value, json!(20));

    Ok(())
}

#[laravel::test(app = app_with_admin_seed)]
async fn seeded_settings_match_the_domain_catalog(app: Application) -> laravel::Result<()> {
    app.seed(seeders::settings).await;

    for spec in app::domain::params::CATALOG {
        let row = db::query!("SELECT value, default_value FROM tbs_settings WHERE code = {spec.code}")
            .select_one()
            .await?
            .expect("setting row");
        let value: serde_json::Value = row.try_get("value")?;
        let default: serde_json::Value = row.try_get("default_value")?;
        assert_eq!(value, default, "{}", spec.code);
        assert_eq!(spec.parse(&value).map(|_| ()), Ok(()), "{} = {value}", spec.code);
        if spec.code == "kontak.wa_admin" {
            assert_eq!(value, json!("+628110000000"));
        }
    }

    Ok(())
}

fn app_with_landline_contact() -> Application {
    app::testing::configure()
        .with_envs([("KONTAK_WA_ADMIN", "+62215551234")])
        .create()
}

#[laravel::test(app = app_with_landline_contact)]
async fn the_settings_seeder_refuses_a_non_mobile_admin_number(_app: Application) {
    assert!(seeders::settings().await.is_err());
}

fn app_without_admin_password() -> Application {
    app::testing::configure()
        .with_envs([
            ("ADMIN_SEED_NAME", "Admin Uji"),
            ("ADMIN_SEED_EMAIL", "admin.baru@example.test"),
            ("ADMIN_SEED_PASSWORD", ""),
        ])
        .create()
}

#[laravel::test(app = app_without_admin_password)]
async fn the_admin_seeder_refuses_an_empty_password(_app: Application) {
    assert!(seeders::admins().await.is_err());
}
