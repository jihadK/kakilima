use laravel::console::{Console, command};
use laravel::db;
use laravel::storage;

use crate::domain::media::Folder;
use crate::models::{SellerProfile, SellerSpot};
use crate::services::images::PRIVATE_DISK;
use crate::services::{media, stall_settings};

/// Make the public 640/160 px copies of stall and spot photos saved before PLAN-02 (AT2-25, J2-05).
/// Safe to run again: photos that already have copies are skipped.
#[command("media:buat-salinan")]
async fn make_copies(console: &mut Console) -> laravel::Result<u8> {
    let mut failed = 0usize;

    let stalls = SellerProfile::query()
        .filter(SellerProfile::stall_photo_public_path.is_null())
        .get()
        .await?;
    let mut made = 0usize;
    for profile in &stalls {
        match stall_settings::make_public_copies(profile).await {
            Ok(true) => made += 1,
            Ok(false) => {
                failed += 1;
                console.warn(format!("Lapak #{}: foto tidak bisa dibaca, dilewati.", profile.id));
            }
            Err(error) => {
                failed += 1;
                console.warn(format!("Lapak #{}: {error}", profile.id));
            }
        }
    }
    console.info(format!(
        "Foto lapak: {made} salinan dibuat, {} diperiksa.",
        stalls.len()
    ));

    let spots = SellerSpot::query()
        .filter(SellerSpot::photo_public_path.is_null())
        .filter(SellerSpot::photo_path.is_not_null())
        .get()
        .await?;
    let mut made = 0usize;
    for spot in &spots {
        match spot_copies(spot).await {
            Ok(true) => made += 1,
            Ok(false) => {
                failed += 1;
                console.warn(format!("Tempat #{}: foto tidak bisa dibaca, dilewati.", spot.id));
            }
            Err(error) => {
                failed += 1;
                console.warn(format!("Tempat #{}: {error}", spot.id));
            }
        }
    }
    console.info(format!(
        "Foto tempat: {made} salinan dibuat, {} diperiksa.",
        spots.len()
    ));

    Ok(u8::from(failed > 0))
}

/// Spot photos keep only the public copies (AT2-27): the private original is removed once the
/// copies are saved.
async fn spot_copies(spot: &SellerSpot) -> laravel::Result<bool> {
    let Some(original) = spot.photo_path.clone() else {
        return Ok(true);
    };
    let bytes = storage::disk(PRIVATE_DISK)?.get(&original).await?;
    let copies = match media::store_copies(Folder::Spots, bytes.to_vec()).await? {
        Ok(copies) => copies,
        Err(_) => return Ok(false),
    };
    let id = i64::try_from(spot.id).unwrap_or_default();
    let (medium, small) = (copies.medium.clone(), copies.small.clone());
    let rows = db::query!(
        "UPDATE tbm_seller_spots SET photo_public_path = {medium}, photo_thumb_path = {small}, photo_path = NULL
         WHERE id = {id} AND photo_public_path IS NULL"
    )
    .update()
    .await?;
    if rows == 0 {
        media::delete_now(copies.paths()).await?;
    } else {
        storage::disk(PRIVATE_DISK)?.delete(&original).await?;
    }
    Ok(true)
}
