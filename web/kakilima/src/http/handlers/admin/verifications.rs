//! W06 verification queue and review screen.

use laravel::config::Section;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::config::portal::Portal;
use crate::http::handlers::admin::{dashboard, sellers, support};
use crate::models::{SellerProfile, VerificationStatus};
use crate::services::sellers as seller_service;

pub async fn index() -> laravel::Result<Page> {
    let queue = dashboard::pending_queue(200).await?;
    let now = laravel::now().timestamp();

    Ok(inertia::render(
        "Admin/Verifications/Index",
        props! { queue, now => now },
    ))
}

pub async fn show(Params(id): Params<u64>, portal: Section<Portal>) -> laravel::Result<Page> {
    let profile = sellers::find_profile(id).await?;
    let seller = sellers::profile_props(&profile, &portal).await?;
    let history = sellers::history(profile.id).await?;
    let reject_reasons = support::reason_items(seller_service::reason_options("VERIFIKASI_TOLAK").await?);
    let resubmitted = history
        .iter()
        .any(|row| row.get("transition_code").and_then(|code| code.as_str()) == Some("V5"));

    let current = i64::try_from(id).unwrap_or_default();
    let next_id: Option<i64> = db::query!(
        "SELECT id FROM tbm_seller_profiles
         WHERE deleted_at IS NULL AND verification_status = 'MENUNGGU_VERIFIKASI' AND id <> {current}
         ORDER BY submitted_at ASC NULLS LAST, id ASC
         LIMIT 1"
    )
    .scalar::<i64>()
    .await?;
    let next = match next_id.and_then(|next| u64::try_from(next).ok()) {
        Some(next) => SellerProfile::find(next)
            .await?
            .filter(|next| next.verification_status == VerificationStatus::MenungguVerifikasi)
            .map(|next| serde_json::json!({ "id": next.id, "business_name": next.business_name })),
        None => None,
    };
    let now = laravel::now().timestamp();

    Ok(inertia::render(
        "Admin/Verifications/Show",
        props! { seller, history, reject_reasons, resubmitted, next, now => now },
    ))
}
