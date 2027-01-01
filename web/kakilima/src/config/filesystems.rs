use laravel::config::filesystems::{Filesystems, LocalDisk};
use laravel::config::{self, Env};

/// AT2-27 / D2-11: public photo copies live on their own disk, served at `/media/…`, apart from the
/// private disk (`local`, `storage/app/private`: KTP and stall originals) which is never mounted.
/// Production swaps this for an S3-compatible disk whose public-read prefix is `media/` only.
#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);

    filesystems.add_disk(
        crate::services::media::DISK,
        LocalDisk::new("storage/app/public/media").mount("/media").public(),
    );

    filesystems
}
