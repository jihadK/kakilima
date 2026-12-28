mod support;

use app::models::Admin;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

use support::PASSWORD;

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/admin").await.assert_redirect_to("/admin/login");
    app.get("/admin/sellers").await.assert_redirect_to("/admin/login");
}

#[laravel::test]
async fn the_login_page_renders(app: Application) {
    app.get("/admin/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Auth/Login");
}

#[laravel::test]
async fn an_admin_logs_in_with_email_and_password(app: Application) -> laravel::Result<()> {
    let admin = support::super_admin().await?;

    app.post("/admin/login")
        .form([("email", admin.email.to_uppercase().as_str()), ("password", PASSWORD)])
        .await
        .assert_redirect_to("/admin")
        .assert_authenticated_as(&admin);

    app.assert_database_has(
        "tbh_audit_logs",
        json!({ "actor_type": "ADMIN", "actor_id": admin.id, "action": "admin.logged_in" }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn a_wrong_password_shows_one_message_for_both_fields(app: Application) -> laravel::Result<()> {
    let admin = support::super_admin().await?;

    app.post("/admin/login")
        .from("/admin/login")
        .form([("email", admin.email.as_str()), ("password", "salah-sandi-123")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_invalid_messages(&[("email", "Email atau kata sandi salah.")])
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn five_failures_lock_the_login_for_fifteen_minutes(app: Application) -> laravel::Result<()> {
    let admin = support::super_admin().await?;

    for _ in 0..5 {
        app.post("/admin/login")
            .from("/admin/login")
            .form([("email", admin.email.as_str()), ("password", "salah-sandi-123")])
            .await
            .assert_invalid(&["email"]);
    }

    app.post("/admin/login")
        .from("/admin/login")
        .form([("email", admin.email.as_str()), ("password", PASSWORD)])
        .await
        .assert_invalid_messages(&[("email", "Terlalu banyak percobaan masuk")])
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn the_lock_is_per_network(app: Application) -> laravel::Result<()> {
    let admin = support::super_admin().await?;

    for _ in 0..5 {
        app.post("/admin/login")
            .with_ip([203, 0, 113, 7])
            .form([("email", admin.email.as_str()), ("password", "salah-sandi-123")])
            .await;
    }

    app.post("/admin/login")
        .with_ip([198, 51, 100, 9])
        .form([("email", admin.email.as_str()), ("password", PASSWORD)])
        .await
        .assert_redirect_to("/admin")
        .assert_authenticated_as(&admin);
    Ok(())
}

#[laravel::test]
async fn a_deactivated_admin_cannot_log_in(app: Application) -> laravel::Result<()> {
    let mut admin = support::regular_admin().await?;
    update!(admin { is_active: false }).await?;

    app.post("/admin/login")
        .from("/admin/login")
        .form([("email", admin.email.as_str()), ("password", PASSWORD)])
        .await
        .assert_invalid_messages(&[("email", "dinonaktifkan")])
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn a_deactivated_admin_is_logged_out_on_the_next_request(app: Application) -> laravel::Result<()> {
    let mut admin = support::regular_admin().await?;
    update!(admin { is_active: false }).await?;

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/login");
    Ok(())
}

#[laravel::test]
async fn a_temporary_password_must_be_changed_first(app: Application) -> laravel::Result<()> {
    let admin = create!(Admin::factory() {
        password: PASSWORD,
        must_change_password: true,
    })
    .await?;

    app.post("/admin/login")
        .form([("email", admin.email.as_str()), ("password", PASSWORD)])
        .await
        .assert_redirect_to("/admin/password");

    app.get("/admin/sellers")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/password");
    app.get("/admin/password")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Auth/ChangePassword");

    app.post("/admin/password")
        .acting_as(&admin)
        .from("/admin/password")
        .form([("password", PASSWORD), ("password_confirmation", PASSWORD)])
        .await
        .assert_invalid(&["password"]);

    app.post("/admin/password")
        .acting_as(&admin)
        .form([
            ("password", "gerobak-bakso-2026"),
            ("password_confirmation", "gerobak-bakso-2026"),
        ])
        .await
        .assert_redirect_to("/admin");

    app.assert_database_has("tbm_admins", json!({ "id": admin.id, "must_change_password": false }))
        .await;
    Ok(())
}

#[laravel::test]
async fn changing_the_password_needs_the_current_one_and_ten_characters(app: Application) -> laravel::Result<()> {
    let admin = support::regular_admin().await?;

    app.put("/admin/profile/password")
        .acting_as(&admin)
        .from("/admin/profile")
        .form([
            ("current_password", "bukan-sandi-ini"),
            ("password", "pendek"),
            ("password_confirmation", "pendek"),
        ])
        .await
        .assert_invalid(&["current_password", "password"]);

    app.put("/admin/profile/password")
        .acting_as(&admin)
        .from("/admin/profile")
        .form([
            ("current_password", PASSWORD),
            ("password", "sate-ayam-madura-2026"),
            ("password_confirmation", "sate-ayam-madura-2026"),
        ])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has(
        "tbh_audit_logs",
        json!({ "actor_id": admin.id, "action": "admin.password_changed" }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn logging_out_ends_the_session(app: Application) -> laravel::Result<()> {
    let admin = support::regular_admin().await?;

    app.post("/admin/logout")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/login")
        .assert_guest();
    Ok(())
}
