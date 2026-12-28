mod support;

use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn deactivating_an_account_needs_a_reason(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    let admin = support::regular_admin().await?;
    let user = User::factory().create().await?;
    let page = format!("/admin/users/{}", user.id);

    app.post(format!("/admin/users/{}/deactivate", user.id))
        .acting_as(&admin)
        .from(&page)
        .await
        .assert_invalid(&["reason_code"]);

    app.post(format!("/admin/users/{}/deactivate", user.id))
        .acting_as(&admin)
        .from(&page)
        .form([("reason_code", "PENIPUAN"), ("note", "Laporan pembeli")])
        .await
        .assert_redirect_back_without_errors();
    app.assert_database_has(
        "tbm_users",
        json!({ "id": user.id, "deactivated_reason_code": "PENIPUAN", "deactivated_by_admin_id": admin.id }),
    )
    .await;

    app.post(format!("/admin/users/{}/activate", user.id))
        .acting_as(&admin)
        .from(&page)
        .await
        .assert_redirect_back_without_errors();
    app.assert_database_has("tbm_users", json!({ "id": user.id, "deactivated_at": null }))
        .await;
    Ok(())
}

#[laravel::test]
async fn a_phone_change_waits_24_hours_and_can_be_cancelled(app: Application) -> laravel::Result<()> {
    let admin = support::regular_admin().await?;
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let page = format!("/admin/users/{}", user.id);
    let url = format!("/admin/users/{}/phone", user.id);

    app.post(&url)
        .acting_as(&admin)
        .from(&page)
        .form([("phone", other.phone.as_str())])
        .await
        .assert_invalid_messages(&[("phone", "sudah dipakai")]);

    app.post(&url)
        .acting_as(&admin)
        .from(&page)
        .form([("phone", "0813 7777 2020")])
        .await
        .assert_redirect_back_without_errors();
    app.assert_database_has("tbm_users", json!({ "id": user.id, "pending_phone": "+6281377772020" }))
        .await;

    app.get(&page)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("account.pending_phone.phone_display", "0813-7777-2020");

    app.delete(&url)
        .acting_as(&admin)
        .from(&page)
        .await
        .assert_redirect_back();
    app.assert_database_has("tbm_users", json!({ "id": user.id, "pending_phone": null }))
        .await;
    Ok(())
}
