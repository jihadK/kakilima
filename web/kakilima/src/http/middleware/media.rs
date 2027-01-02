//! BUG-009 / U2-56: the disk mounts (`/media`, `/storage`, …) serve files only.
//!
//! The framework opens whatever path is asked for. A folder fails with an I/O error (Windows:
//! "Access is denied") that became a 500 whose debug page showed the disk path. A request for a
//! folder, a mount root, or anything that is not a file on the disk answers a plain 404 here
//! before the file server runs; a server error while serving a mounted file is logged (path
//! only) and also answered with 404, so no disk detail ever reaches the client.

use laravel::config::filesystems::DiskConfig;
use laravel::http::{Method, Next, middleware};
use laravel::prelude::*;
use laravel::storage;

/// The disk whose mount holds `path`, and the rest of the path on that disk, the way the
/// framework matches it (percent-decoded, empty and `.` segments dropped, longest mount wins).
fn mounted(path: &str) -> Option<(String, String)> {
    let decoded = percent_encoding::percent_decode_str(path).decode_utf8_lossy();
    let segments: Vec<&str> = decoded
        .split('/')
        .filter(|segment| !segment.is_empty() && *segment != ".")
        .collect();
    let config = laravel::config();
    config
        .filesystems
        .disks
        .iter()
        .filter_map(|(name, disk)| {
            let DiskConfig::Local(local) = disk else { return None };
            let mount: Vec<&str> = local
                .mount
                .as_deref()?
                .split('/')
                .filter(|segment| !segment.is_empty())
                .collect();
            segments
                .starts_with(&mount)
                .then(|| (name.clone(), segments[mount.len()..].join("/"), mount.len()))
        })
        .max_by_key(|(_, _, length)| *length)
        .map(|(name, tail, _)| (name, tail))
}

async fn is_folder(disk: &str, tail: &str) -> bool {
    if tail.is_empty() {
        return true;
    }
    match storage::disk(disk) {
        // An error (bad path, unreadable) is treated like a folder: never served.
        Ok(disk) => disk.directory_exists(tail).await.unwrap_or(true),
        Err(_) => true,
    }
}

#[middleware]
pub async fn files_only_on_mounts(request: Request, next: Next) -> Response {
    let reads = request.method() == Method::GET || request.method() == Method::HEAD;
    let Some((disk, tail)) = reads.then(|| mounted(request.path())).flatten() else {
        return next.run(request).await;
    };
    if is_folder(&disk, &tail).await {
        return laravel::abort(404).into_response();
    }
    let response = next.run(request).await;
    if response.status().is_server_error() {
        tracing::warn!(disk = %disk, status = response.status().as_u16(), "mounted file could not be served");
        return laravel::abort(404).into_response();
    }
    response
}
