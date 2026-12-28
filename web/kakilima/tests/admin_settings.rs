mod support;

use app::models::Setting;
use laravel::db;
use laravel::testing::prelude::*;

async fn setting_url(code: &str) -> laravel::Result<String> {
    let setting = Setting::query()
        .filter(Setting::code.eq(code))
        .first()
        .await?
        .expect("seeded setting");
    Ok(format!("/admin/settings/{}", setting.id))
}

#[laravel::test]
async fn a_super_admin_changes_a_parameter_with_a_reason(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    let admin = support::super_admin().await?;

    app.put(&setting_url("pesanan.batas_respons_menit").await?)
        .acting_as(&admin)
        .form([
            ("value", "8"),
            ("reason", "Pedagang butuh waktu lebih."),
            ("acknowledged", "on"),
        ])
        .await
        .assert_redirect_to("/admin/settings");

    app.assert_database_has(
        "tbs_settings",
        json!({ "code": "pesanan.batas_respons_menit", "value": 8, "updated_by_admin_id": admin.id }),
    )
    .await;
    app.assert_database_has(
        "tbh_setting_histories",
        json!({ "old_value": 5, "new_value": 8, "reason": "Pedagang butuh waktu lebih.", "admin_id": admin.id }),
    )
    .await;
    app.assert_database_has(
        "tbh_audit_logs",
        json!({ "action": "setting.updated", "actor_id": admin.id }),
    )
    .await;

    app.get("/admin/settings/history")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("history.total", 1)
        .equals("history.data.0.code", "pesanan.batas_respons_menit");
    Ok(())
}

#[laravel::test]
async fn values_outside_the_range_are_refused(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    let admin = support::super_admin().await?;

    app.put(&setting_url("pesanan.batas_respons_menit").await?)
        .acting_as(&admin)
        .from("/admin/settings")
        .form([("value", "45"), ("reason", "Uji"), ("acknowledged", "on")])
        .await
        .assert_redirect_back_with_errors(&["value"])
        .assert_invalid_messages(&[("value", "Nilai harus antara 2 dan 30")]);

    app.assert_database_count("tbh_setting_histories", 0).await;
    Ok(())
}

#[laravel::test]
async fn cross_parameter_rules_are_checked(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    let admin = support::super_admin().await?;
    db::query!("UPDATE tbs_settings SET value = '120' WHERE code = 'lokasi.interval_kirim_detik'")
        .update()
        .await?;

    app.put(&setting_url("lokasi.sembunyi_menit").await?)
        .acting_as(&admin)
        .from("/admin/settings")
        .form([("value", "5"), ("reason", "Uji"), ("acknowledged", "on")])
        .await
        .assert_invalid_messages(&[("value", "Batas sembunyi terlalu pendek")]);

    app.put(&setting_url("lokasi.sembunyi_menit").await?)
        .acting_as(&admin)
        .from("/admin/settings")
        .form([("value", "6"), ("reason", "Uji"), ("acknowledged", "on")])
        .await
        .assert_redirect_to("/admin/settings");
    Ok(())
}

#[laravel::test]
async fn a_reason_and_the_acknowledgement_are_required(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    let admin = support::super_admin().await?;
    let url = setting_url("pesanan.batas_respons_menit").await?;

    app.put(&url)
        .acting_as(&admin)
        .from("/admin/settings")
        .form([("value", "8"), ("acknowledged", "on")])
        .await
        .assert_invalid(&["reason"]);

    app.put(&url)
        .acting_as(&admin)
        .from("/admin/settings")
        .form([("value", "8"), ("reason", "Uji")])
        .await
        .assert_invalid(&["acknowledged"]);

    app.assert_database_has(
        "tbs_settings",
        json!({ "code": "pesanan.batas_respons_menit", "value": 5 }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn decimal_values_accept_a_comma(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    let admin = support::super_admin().await?;

    app.put(&setting_url("pesanan.radius_antar_default_km").await?)
        .acting_as(&admin)
        .form([("value", "2,5"), ("reason", "Uji koma"), ("acknowledged", "on")])
        .await
        .assert_redirect_to("/admin/settings");

    app.assert_database_has(
        "tbs_settings",
        json!({ "code": "pesanan.radius_antar_default_km", "value": 2.5 }),
    )
    .await;
    Ok(())
}

/// TODO(KP-1): while the owner decides the backwards ranges, W09 still saves these values with only
/// the day bounded (PLAN-01 v1.5 D-16).
#[laravel::test]
async fn kp1_order_deadline_can_still_be_changed(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    let admin = support::super_admin().await?;
    let url = setting_url("po.batas_pesan_default").await?;

    app.put(&url)
        .acting_as(&admin)
        .form([
            ("days_before", "1"),
            ("time", "19:30"),
            ("reason", "Uji KP-1"),
            ("acknowledged", "on"),
        ])
        .await
        .assert_redirect_to("/admin/settings");
    app.assert_database_has(
        "tbh_setting_histories",
        json!({ "new_value": { "days_before": 1, "time": "19:30" }, "admin_id": admin.id }),
    )
    .await;

    app.put(&url)
        .acting_as(&admin)
        .from("/admin/settings")
        .form([
            ("days_before", "4"),
            ("time", "19:30"),
            ("reason", "Uji KP-1"),
            ("acknowledged", "on"),
        ])
        .await
        .assert_invalid_messages(&[("time", "Pilih H-1 sampai H-3")]);
    Ok(())
}

#[laravel::test]
async fn an_equal_decimal_is_not_shown_as_changed_nor_saved_again(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    let admin = support::super_admin().await?;
    db::query!(
        "UPDATE tbs_settings SET value = '2.0', default_value = '2' WHERE code = 'pesanan.radius_antar_default_km'"
    )
    .update()
    .await?;

    app.get("/admin/settings")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .satisfies("groups", |groups: serde_json::Value| {
            groups
                .as_array()
                .into_iter()
                .flatten()
                .flat_map(|group| group["items"].as_array().cloned().unwrap_or_default())
                .find(|item| item["code"] == "pesanan.radius_antar_default_km")
                .is_some_and(|item| item["changed"] == false)
        });

    app.put(&setting_url("pesanan.radius_antar_default_km").await?)
        .acting_as(&admin)
        .from("/admin/settings")
        .form([("value", "2"), ("reason", "Uji sama"), ("acknowledged", "on")])
        .await
        .assert_invalid_messages(&[("value", "sama dengan nilai sekarang")]);
    app.assert_database_count("tbh_setting_histories", 0).await;
    Ok(())
}
