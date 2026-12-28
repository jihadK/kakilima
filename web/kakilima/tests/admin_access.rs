mod support;

use app::models::{Admin, Setting};
use laravel::testing::prelude::*;

async fn setting_id(code: &str) -> laravel::Result<u64> {
    Ok(Setting::query()
        .filter(Setting::code.eq(code))
        .first()
        .await?
        .expect("seeded setting")
        .id)
}

#[laravel::test]
async fn every_admin_page_renders_for_a_super_admin(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    let admin = support::super_admin().await?;
    let seller = support::verified_seller().await?;
    let pending = support::pending_seller().await?;

    let pages = [
        ("/admin".to_owned(), "Admin/Dashboard"),
        ("/admin/sellers".to_owned(), "Admin/Sellers/Index"),
        ("/admin/sellers/create".to_owned(), "Admin/Sellers/Create"),
        (format!("/admin/sellers/{}", seller.id), "Admin/Sellers/Show"),
        (
            format!("/admin/sellers/{}/registered", seller.id),
            "Admin/Sellers/Registered",
        ),
        ("/admin/verifications".to_owned(), "Admin/Verifications/Index"),
        (
            format!("/admin/verifications/{}", pending.id),
            "Admin/Verifications/Show",
        ),
        ("/admin/users".to_owned(), "Admin/Users/Index"),
        (format!("/admin/users/{}", seller.user_id), "Admin/Users/Show"),
        ("/admin/categories".to_owned(), "Admin/Categories/Index"),
        ("/admin/settings".to_owned(), "Admin/Settings/Index"),
        ("/admin/settings/history".to_owned(), "Admin/Settings/History"),
        ("/admin/admins".to_owned(), "Admin/Admins/Index"),
        ("/admin/profile".to_owned(), "Admin/Profile/Show"),
    ];
    for (url, component) in pages {
        app.get(&url)
            .acting_as(&admin)
            .await
            .assert_ok()
            .assert_inertia()
            .component(component);
    }
    Ok(())
}

#[laravel::test]
async fn filters_and_search_narrow_the_seller_list(app: Application) -> laravel::Result<()> {
    let admin = support::regular_admin().await?;
    support::verified_seller().await?;
    support::pending_seller().await?;

    app.get("/admin/sellers?status=MENUNGGU_VERIFIKASI")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("sellers.total", 1)
        .equals("sellers.data.0.business_name", "Sate Madura Pak Rozak");

    app.get("/admin/sellers?q=darto")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("sellers.total", 1)
        .equals("sellers.data.0.business_name", "Bakso Pak Darto");
    Ok(())
}

#[laravel::test]
async fn an_admin_cannot_open_or_post_to_super_admin_routes(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    let admin = support::regular_admin().await?;
    let other = support::regular_admin().await?;
    let setting = setting_id("pesanan.batas_respons_menit").await?;

    app.get("/admin/admins").acting_as(&admin).await.assert_forbidden();
    app.post("/admin/admins")
        .acting_as(&admin)
        .form([
            ("name", "Fajar Nugroho"),
            ("email", "fajar@example.test"),
            ("role", "SUPER_ADMIN"),
        ])
        .await
        .assert_forbidden();
    app.post(format!("/admin/admins/{}/password", other.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();
    app.post(format!("/admin/admins/{}/deactivate", other.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();
    app.put(format!("/admin/settings/{setting}"))
        .acting_as(&admin)
        .form([("value", "8"), ("reason", "Uji"), ("acknowledged", "on")])
        .await
        .assert_forbidden();

    app.assert_database_missing("tbm_admins", json!({ "email": "fajar@example.test" }))
        .await;
    app.assert_database_has(
        "tbs_settings",
        json!({ "code": "pesanan.batas_respons_menit", "value": 5 }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn an_admin_sees_parameters_read_only(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    let admin = support::regular_admin().await?;

    app.get("/admin/settings")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("can_edit", false)
        .equals("auth.admin.is_super", false);
    Ok(())
}

#[laravel::test]
async fn the_contact_number_is_masked(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    let admin = support::super_admin().await?;
    laravel::db::query!("UPDATE tbs_settings SET value = '\"+628110001111\"' WHERE code = 'kontak.wa_admin'")
        .update()
        .await?;

    app.get("/admin/settings")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .satisfies("groups", |groups: serde_json::Value| {
            groups.to_string().contains("•••• 1111") && !groups.to_string().contains("8110001111")
        });
    Ok(())
}

#[laravel::test]
async fn a_super_admin_creates_an_admin_with_a_one_time_password(app: Application) -> laravel::Result<()> {
    let admin = support::super_admin().await?;

    app.post("/admin/admins")
        .acting_as(&admin)
        .form([
            ("name", "Fajar Nugroho"),
            ("email", "Fajar@Example.test"),
            ("role", "ADMIN"),
        ])
        .follow_redirects()
        .await
        .assert_inertia()
        .has_flash("temporary_password.password");

    app.assert_database_has(
        "tbm_admins",
        json!({ "email": "fajar@example.test", "role": "ADMIN", "must_change_password": true }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn a_super_admin_cannot_deactivate_their_own_account(app: Application) -> laravel::Result<()> {
    let me = support::super_admin().await?;
    let other = support::regular_admin().await?;

    app.post(format!("/admin/admins/{}/deactivate", me.id))
        .acting_as(&me)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.kind", "error");
    app.assert_database_has("tbm_admins", json!({ "id": me.id, "is_active": true }))
        .await;

    app.post(format!("/admin/admins/{}/deactivate", other.id))
        .acting_as(&me)
        .await
        .assert_redirect();
    app.assert_database_has("tbm_admins", json!({ "id": other.id, "is_active": false }))
        .await;
    let other = Admin::find_or_fail(other.id).await?;
    app.get("/admin")
        .acting_as(&other)
        .await
        .assert_redirect_to("/admin/login");
    Ok(())
}

#[laravel::test]
async fn resetting_a_password_forces_a_change_at_next_login(app: Application) -> laravel::Result<()> {
    let me = support::super_admin().await?;
    let target = support::regular_admin().await?;

    app.post(format!("/admin/admins/{}/password", target.id))
        .acting_as(&me)
        .follow_redirects()
        .await
        .assert_inertia()
        .has_flash("temporary_password.password");

    app.assert_database_has("tbm_admins", json!({ "id": target.id, "must_change_password": true }))
        .await;
    app.post("/admin/login")
        .form([("email", target.email.as_str()), ("password", support::PASSWORD)])
        .await
        .assert_guest();
    Ok(())
}
