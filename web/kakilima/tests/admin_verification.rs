mod support;

use app::models::{SellerProfile, VerificationStatus};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_queue_lists_pending_registrations_oldest_first(app: Application) -> laravel::Result<()> {
    let admin = support::regular_admin().await?;
    let seller = support::pending_seller().await?;
    support::verified_seller().await?;

    app.get("/admin/verifications")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Verifications/Index")
        .has_count("queue", 1)
        .equals("queue.0.id", seller.id)
        .equals("queue.0.resubmitted", false)
        .equals("pending_verifications", 1);
    Ok(())
}

#[laravel::test]
async fn approving_verifies_the_seller_and_notifies_them(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    let admin = support::regular_admin().await?;
    let seller = support::pending_seller().await?;

    app.post(format!("/admin/sellers/{}/approve", seller.id))
        .acting_as(&admin)
        .from(&format!("/admin/verifications/{}", seller.id))
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has(
        "tbm_seller_profiles",
        json!({ "id": seller.id, "verification_status": "TERVERIFIKASI", "verified_by_admin_id": admin.id }),
    )
    .await;
    app.assert_database_has(
        "tbh_seller_verification_histories",
        json!({ "seller_profile_id": seller.id, "transition_code": "V3", "actor_type": "ADMIN", "actor_id": admin.id }),
    )
    .await;
    app.assert_database_has(
        "tbr_notifications",
        json!({ "user_id": seller.user_id, "target": { "screen": "SELLER_HOME", "id": null } }),
    )
    .await;
    app.assert_database_has(
        "tbh_audit_logs",
        json!({ "action": "seller.approved", "subject_type": "seller_profile", "subject_id": seller.id }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn approving_twice_does_not_write_history_twice(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    let admin = support::regular_admin().await?;
    let seller = support::pending_seller().await?;
    let url = format!("/admin/sellers/{}/approve", seller.id);

    app.post(&url).acting_as(&admin).await.assert_redirect();
    app.post(&url)
        .acting_as(&admin)
        .from(&format!("/admin/verifications/{}", seller.id))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.kind", "error");

    app.assert_database_count("tbh_seller_verification_histories", 1).await;
    Ok(())
}

#[laravel::test]
async fn rejecting_needs_a_reason_from_the_list(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    let admin = support::regular_admin().await?;
    let seller = support::pending_seller().await?;
    let url = format!("/admin/sellers/{}/reject", seller.id);
    let page = format!("/admin/verifications/{}", seller.id);

    app.post(&url)
        .acting_as(&admin)
        .from(&page)
        .form([("note", "Foto buram")])
        .await
        .assert_redirect_back_with_errors(&["reason_code"]);

    app.post(&url)
        .acting_as(&admin)
        .from(&page)
        .form([("reason_code", "TIDAK_ADA_DI_DAFTAR")])
        .await
        .assert_invalid(&["reason_code"]);

    app.post(&url)
        .acting_as(&admin)
        .from(&page)
        .form([("reason_code", "LAINNYA")])
        .await
        .assert_invalid(&["note"]);

    let still = SellerProfile::find_or_fail(seller.id).await?;
    assert_eq!(still.verification_status, VerificationStatus::MenungguVerifikasi);
    Ok(())
}

#[laravel::test]
async fn rejecting_records_the_reason_and_note(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    let admin = support::regular_admin().await?;
    let seller = support::pending_seller().await?;

    app.post(format!("/admin/sellers/{}/reject", seller.id))
        .acting_as(&admin)
        .from(&format!("/admin/verifications/{}", seller.id))
        .form([
            ("reason_code", "FOTO_KTP_TIDAK_JELAS"),
            ("note", "Foto KTP terpotong di bagian nama."),
        ])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has(
        "tbm_seller_profiles",
        json!({ "id": seller.id, "verification_status": "DITOLAK", "status_reason_code": "FOTO_KTP_TIDAK_JELAS" }),
    )
    .await;
    app.assert_database_has(
        "tbh_seller_verification_histories",
        json!({ "seller_profile_id": seller.id, "transition_code": "V4", "reason_code": "FOTO_KTP_TIDAK_JELAS" }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn a_verified_seller_can_be_deactivated_and_reactivated(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    let admin = support::regular_admin().await?;
    let seller = support::verified_seller().await?;
    let page = format!("/admin/sellers/{}", seller.id);

    app.post(format!("/admin/sellers/{}/deactivate", seller.id))
        .acting_as(&admin)
        .from(&page)
        .form([("reason_code", "MELANGGAR_ATURAN")])
        .await
        .assert_redirect_back_without_errors();
    app.assert_database_has(
        "tbm_seller_profiles",
        json!({ "id": seller.id, "verification_status": "NONAKTIF" }),
    )
    .await;

    app.post(format!("/admin/sellers/{}/reactivate", seller.id))
        .acting_as(&admin)
        .from(&page)
        .await
        .assert_redirect_back_without_errors();
    app.assert_database_has(
        "tbm_seller_profiles",
        json!({ "id": seller.id, "verification_status": "TERVERIFIKASI" }),
    )
    .await;
    app.assert_database_has("tbh_seller_verification_histories", json!({ "transition_code": "V7" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn guests_cannot_approve(app: Application) -> laravel::Result<()> {
    let seller = support::pending_seller().await?;

    app.post(format!("/admin/sellers/{}/approve", seller.id))
        .await
        .assert_redirect_to("/admin/login");
    app.assert_database_count("tbh_seller_verification_histories", 0).await;
    Ok(())
}
