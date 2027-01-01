use laravel::db;
use laravel::queue::{Queueable, job};
use laravel::storage;

use crate::services::images::PRIVATE_DISK;
use crate::services::media;

/// J2-05 (AT2-28): deletes replaced public copies and replaced private stall originals, unless a
/// row points at them again. Missing files are skipped, so a retry is harmless.
#[derive(Queueable)]
pub struct DeleteUnusedMedia {
    pub public: Vec<String>,
    pub private: Vec<String>,
}

#[job(name = "media.delete_unused")]
impl DeleteUnusedMedia {
    async fn handle(self) -> laravel::Result<()> {
        let mut unused_public = Vec::new();
        for path in self.public {
            if !referenced(&path).await? {
                unused_public.push(path);
            }
        }
        media::delete_now(unused_public).await?;

        let disk = storage::disk(PRIVATE_DISK)?;
        for path in self.private {
            // Only replaced stall originals are queued here; KTP photos never are.
            if path.starts_with("sellers/stall/") && !referenced(&path).await? {
                disk.delete(&path).await?;
            }
        }
        Ok(())
    }
}

async fn referenced(path: &str) -> laravel::Result<bool> {
    let found = db::query!(
        "SELECT 1 FROM tbm_seller_profiles
          WHERE stall_photo_path = {path} OR stall_photo_public_path = {path} OR stall_photo_thumb_path = {path}
         UNION ALL
         SELECT 1 FROM tbm_seller_spots
          WHERE photo_path = {path} OR photo_public_path = {path} OR photo_thumb_path = {path}
         UNION ALL
         SELECT 1 FROM tbm_product_photos WHERE path = {path} OR thumb_path = {path}
         LIMIT 1"
    )
    .scalar::<i32>()
    .await?;
    Ok(found.is_some())
}
