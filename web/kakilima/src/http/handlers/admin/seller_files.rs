//! Private seller photos. Nothing is publicly mounted: the stall photo is served to logged-in
//! Admins, and the KTP photo only through a signed URL valid for 5 minutes that an Admin gets by
//! asking for it (each request writes `seller.ktp_viewed` to the audit log, AT-11/AT-24).

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::Inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::storage;
use laravel::url;
use laravel::validation::{InvalidInput, ValidRequest};
use serde_json::json;

use crate::http::handlers::admin::{sellers::find_profile, support};
use crate::models::Admin;
use crate::services::audit::{self, Subject};
use crate::services::images::{self, PRIVATE_DISK};

fn private_file(path: &str) -> laravel::Result<Response> {
    Ok(storage::disk(PRIVATE_DISK)?
        .response(path)?
        .into_response()
        .with_header("cache-control", "private, no-store")
        .with_header("x-content-type-options", "nosniff"))
}

pub async fn stall(Params(id): Params<u64>) -> laravel::Result<Response> {
    let profile = find_profile(id).await?;
    private_file(&profile.stall_photo_path)
}

/// Creates the short-lived link and records who opened it.
pub async fn reveal(
    Authenticated(admin): Authenticated<Admin>,
    Params(id): Params<u64>,
    inertia: Inertia,
    request: Request,
) -> laravel::Result<Response> {
    let profile = find_profile(id).await?;
    if profile.ktp_photo_path.is_none() {
        laravel::abort!(404, "Tidak ada foto KTP.");
    }

    audit::admin(
        admin.id,
        "seller.ktp_viewed",
        Some(Subject::new("seller_profile", profile.id)),
        None,
        Some(&support::ip(&request)),
    )
    .await?;

    let link = url::temporary_signed_route(ktp, 5.minutes(), profile.id)?;
    Ok(inertia
        .flash("ktp_url", json!({ "seller_id": profile.id, "url": link }))
        .back()
        .into_response())
}

/// Behind both the Admin session and `ValidateSignature`.
pub async fn ktp(Params(id): Params<u64>) -> laravel::Result<Response> {
    let profile = find_profile(id).await?;
    let Some(path) = profile.ktp_photo_path.as_deref() else {
        laravel::abort!(404);
    };
    private_file(path)
}

#[laravel::input]
#[validate(authenticated)]
pub struct KtpUpload {
    #[validate(
        required.message("Pilih foto KTP."),
        mimes("jpg", "png").message("Foto harus JPG atau PNG."),
        max_kilobytes(5120).message("Ukuran foto maksimal 5 MB."),
        label = "foto KTP"
    )]
    ktp_photo: Option<UploadedFile>,
}

/// W05 "Unggah foto KTP" (AT-24): optional, after the merchant agrees verbally.
pub async fn upload(
    Authenticated(admin): Authenticated<Admin>,
    Params(id): Params<u64>,
    form: ValidRequest<KtpUpload>,
) -> laravel::Result<Redirect> {
    let mut profile = find_profile(id).await?;
    let Some(file) = form.ktp_photo.as_ref() else {
        let mut errors = InvalidInput::new();
        errors.add("ktp_photo", "Pilih foto KTP.");
        return Err(errors.into());
    };
    let bytes = file.bytes().await?;
    let Some((kind, clean)) = images::strip_metadata(&bytes) else {
        let mut errors = InvalidInput::new();
        errors.add("ktp_photo", "File foto rusak atau bukan JPG/PNG.");
        return Err(errors.into());
    };
    let path = images::store_private("sellers/ktp", kind, &clean).await?;
    let replaced = profile.ktp_photo_path.clone();

    update!(profile {
        ktp_photo_path: Some(path)
    })
    .await?;
    if let Some(old) = replaced {
        storage::disk(PRIVATE_DISK)?.delete(&old).await?;
    }
    audit::admin(
        admin.id,
        "seller.ktp_uploaded",
        Some(Subject::new("seller_profile", profile.id)),
        None,
        Some(&support::ip(form.request())),
    )
    .await?;
    support::toast("Foto KTP tersimpan.")?;

    Ok(Redirect::back())
}
