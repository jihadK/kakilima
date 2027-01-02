use laravel::console::{Console, command};

use crate::services::tokens;

/// Delete app login tokens that expired more than a day ago (scheduled daily).
#[command("token:bersihkan")]
async fn prune(console: &mut Console) -> laravel::Result<u8> {
    let deleted = tokens::prune(laravel::now().timestamp()).await?;
    console.info(format!("{deleted} token kedaluwarsa dihapus."));
    Ok(0)
}
