//! Shared setup for the Admin portal tests.
#![allow(dead_code)]

use app::models::{
    Admin, AdminRole, Category, RegistrationChannel, SellerProfile, SellerType, User, VerificationStatus,
};
use app::seeders;
use laravel::model::create;

pub const PASSWORD: &str = "sandi-uji-portal-123";

/// Categories, reason options and the 39 parameters.
pub async fn masters() -> laravel::Result<()> {
    seeders::categories().await?;
    seeders::reason_options().await?;
    seeders::settings().await?;
    Ok(())
}

pub async fn admin(role: AdminRole) -> laravel::Result<Admin> {
    create!(Admin::factory() {
        role,
        password: PASSWORD,
        must_change_password: false,
    })
    .await
}

pub async fn super_admin() -> laravel::Result<Admin> {
    admin(AdminRole::SuperAdmin).await
}

pub async fn regular_admin() -> laravel::Result<Admin> {
    admin(AdminRole::Admin).await
}

/// A self-registered profile waiting in the queue (V2).
pub async fn pending_seller() -> laravel::Result<SellerProfile> {
    let user = User::factory().create().await?;
    let category = Category::factory().create().await?;
    create!(SellerProfile {
        user_id: user.id,
        business_name: "Sate Madura Pak Rozak",
        category_id: category.id,
        seller_type: SellerType::Keliling,
        stall_photo_path: "sellers/stall/uji.jpg",
        ktp_photo_path: "sellers/ktp/uji.jpg",
        registration_channel: RegistrationChannel::Mandiri,
        verification_status: VerificationStatus::MenungguVerifikasi,
        submitted_at: laravel::now(),
    })
    .await
}

/// A profile registered by an Admin, already verified (V1).
pub async fn verified_seller() -> laravel::Result<SellerProfile> {
    let user = User::factory().create().await?;
    let category = Category::factory().create().await?;
    create!(SellerProfile {
        user_id: user.id,
        business_name: "Bakso Pak Darto",
        category_id: category.id,
        seller_type: SellerType::Keliling,
        stall_photo_path: "sellers/stall/uji.jpg",
        registration_channel: RegistrationChannel::Admin,
        verification_status: VerificationStatus::Terverifikasi,
        verified_at: laravel::now(),
    })
    .await
}
