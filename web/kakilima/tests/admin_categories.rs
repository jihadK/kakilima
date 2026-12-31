mod support;

use app::models::Category;
use laravel::db;
use laravel::http::client::Attachment;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_category_in_use_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let admin = support::regular_admin().await?;
    let seller = support::verified_seller().await?;

    app.delete(format!("/admin/categories/{}", seller.category_id))
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.kind", "error");

    app.assert_database_has("tbm_categories", json!({ "id": seller.category_id }))
        .await;
    Ok(())
}

#[laravel::test]
async fn an_unused_category_can_be_deleted(app: Application) -> laravel::Result<()> {
    let admin = support::regular_admin().await?;
    let category = Category::factory().create().await?;

    app.delete(format!("/admin/categories/{}", category.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/categories");

    app.assert_database_missing("tbm_categories", json!({ "id": category.id }))
        .await;
    Ok(())
}

#[laravel::test]
async fn category_names_are_unique_regardless_of_case(app: Application) -> laravel::Result<()> {
    let admin = support::regular_admin().await?;
    let category = Category::factory().create().await?;

    app.post("/admin/categories")
        .acting_as(&admin)
        .from("/admin/categories")
        .form([("name", category.name.to_uppercase().as_str()), ("is_active", "on")])
        .await
        .assert_invalid(&["name"]);

    app.post("/admin/categories")
        .acting_as(&admin)
        .form([("name", "Wedang & Minuman Hangat"), ("is_active", "on")])
        .await
        .assert_redirect_to("/admin/categories");
    app.assert_database_has(
        "tbm_categories",
        json!({ "name": "Wedang & Minuman Hangat", "slug": "wedang-minuman-hangat", "is_active": true }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn an_in_use_category_can_be_switched_off(app: Application) -> laravel::Result<()> {
    let admin = support::regular_admin().await?;
    let seller = support::verified_seller().await?;

    app.post(format!("/admin/categories/{}/active", seller.category_id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/categories");

    app.assert_database_has(
        "tbm_categories",
        json!({ "id": seller.category_id, "is_active": false }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn categories_can_be_reordered(app: Application) -> laravel::Result<()> {
    let admin = support::regular_admin().await?;
    let first = Category::factory().create().await?;
    let second = Category::factory().create().await?;

    app.post("/admin/categories/order")
        .acting_as(&admin)
        .json(json!({ "ids": [second.id, first.id] }))
        .await
        .assert_redirect();

    let reloaded_first = Category::find_or_fail(first.id).await?;
    let reloaded_second = Category::find_or_fail(second.id).await?;
    assert!(reloaded_second.sort_order < reloaded_first.sort_order);
    Ok(())
}

#[laravel::test]
async fn category_icons_must_be_png(app: Application) -> laravel::Result<()> {
    let admin = support::regular_admin().await?;

    app.post("/admin/categories")
        .acting_as(&admin)
        .from("/admin/categories")
        .attach("icon", Attachment::fake("ikon.svg", 2_000))
        .form([("name", "Kategori Baru")])
        .await
        .assert_invalid(&["icon"]);
    Ok(())
}

#[laravel::test]
async fn bug_003_names_differing_only_in_inner_spaces_are_the_same(app: Application) -> laravel::Result<()> {
    let admin = support::regular_admin().await?;

    app.post("/admin/categories")
        .acting_as(&admin)
        .form([("name", "  Bakso   &  Mie Ayam "), ("is_active", "on")])
        .await
        .assert_redirect_to("/admin/categories");
    app.assert_database_has("tbm_categories", json!({ "name": "Bakso & Mie Ayam" }))
        .await;

    app.post("/admin/categories")
        .acting_as(&admin)
        .from("/admin/categories")
        .form([("name", "bakso  &  mie\tayam"), ("is_active", "on")])
        .await
        .assert_invalid_messages(&[("name", "sudah dipakai")]);

    // A row stored before the fix, with a double space, still blocks its twin.
    db::query!("INSERT INTO tbm_categories (name, slug, sort_order, is_active) VALUES ('Es  Teh', 'es-teh', 99, true)")
        .insert()
        .await?;
    app.post("/admin/categories")
        .acting_as(&admin)
        .from("/admin/categories")
        .form([("name", "Es Teh"), ("is_active", "on")])
        .await
        .assert_invalid_messages(&[("name", "sudah dipakai")]);
    app.assert_database_count("tbm_categories", 2).await;
    Ok(())
}
