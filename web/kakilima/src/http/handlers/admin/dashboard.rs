//! W02 Dashboard: real counts for PLAN-01; order-based rings stay "—" until PLAN-04.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::json;

use crate::http::handlers::admin::support;
use crate::models::Admin;

#[derive(Debug, Serialize, db::FromRow)]
pub struct QueueItem {
    pub id: i64,
    pub business_name: String,
    pub owner_name: Option<String>,
    pub category_name: String,
    pub registration_channel: String,
    pub submitted_at: Option<Timestamp>,
    pub timezone: String,
    pub resubmitted: bool,
}

pub async fn pending_queue(limit: i64) -> laravel::Result<Vec<QueueItem>> {
    db::query!(
        "SELECT s.id, s.business_name, u.name AS owner_name, c.name AS category_name,
                s.registration_channel, s.submitted_at, s.timezone,
                EXISTS (SELECT 1 FROM tbh_seller_verification_histories h
                        WHERE h.seller_profile_id = s.id AND h.transition_code = 'V5') AS resubmitted
         FROM tbm_seller_profiles s
         JOIN tbm_users u ON u.id = s.user_id
         JOIN tbm_categories c ON c.id = s.category_id
         WHERE s.deleted_at IS NULL AND s.verification_status = 'MENUNGGU_VERIFIKASI'
         ORDER BY s.submitted_at ASC NULLS LAST, s.id ASC
         LIMIT {limit}"
    )
    .select_as::<QueueItem>()
    .await
}

#[derive(Debug, Serialize, db::FromRow)]
struct Counts {
    verified: i64,
    verified_week: i64,
    pending: i64,
    pending_overdue: i64,
    inactive: i64,
    sellers: i64,
    buyers: i64,
    buyers_week: i64,
    signups_week: i64,
    signups_week_admin: i64,
    signups_week_self: i64,
    verified_within_day: i64,
    verified_reviewed: i64,
}

#[derive(Debug, Serialize, db::FromRow)]
struct ActivityRow {
    action: String,
    business_name: Option<String>,
    admin_name: Option<String>,
    /// PLAN-02 rows carry a ready sentence (`changes.summary`, e.g. "Menambah dagangan Es teh").
    summary: Option<String>,
    created_at: Timestamp,
}

#[derive(Debug, Serialize)]
struct Activity {
    #[serde(flatten)]
    row: ActivityRow,
    label: &'static str,
    tone: &'static str,
}

/// W02 "Aktivitas hari ini": audit actions shown, with an everyday label and the dot colour
/// (`hijau`/`kuning`/`merah`/`biru`). The Tersedia/Habis switch and drag order are left out:
/// they happen many times a day and would push everything else off the card.
const ACTIVITY: &[(&str, &str, &str)] = &[
    ("seller.registered", "Pedagang didaftarkan", "hijau"),
    ("seller.approved", "Verifikasi disetujui", "hijau"),
    ("seller.rejected", "Pendaftaran ditolak", "merah"),
    ("seller.deactivated", "Pedagang dinonaktifkan", "merah"),
    ("seller.reactivated", "Pedagang diaktifkan lagi", "hijau"),
    ("setting.updated", "Parameter diubah", "biru"),
    ("product.create", "Dagangan ditambahkan", "hijau"),
    ("product.update", "Dagangan diubah", "biru"),
    ("product.hide", "Dagangan disembunyikan dari pembeli", "merah"),
    ("product.unhide", "Dagangan ditampilkan lagi", "hijau"),
    ("product.delete", "Dagangan dihapus", "kuning"),
    ("spot.create", "Tempat mangkal ditambahkan", "hijau"),
    ("spot.update", "Tempat mangkal diubah", "biru"),
    ("spot.delete", "Tempat mangkal dihapus", "kuning"),
    ("schedule.replace", "Jadwal tempat diubah", "biru"),
    ("seller.profile_update", "Identitas lapak diubah", "biru"),
    ("seller.settings_update", "Pengaturan lapak diubah", "biru"),
    ("session.admin_stop", "Sesi jualan dihentikan Admin", "kuning"),
];

fn activity_text(action: &str) -> (&'static str, &'static str) {
    ACTIVITY
        .iter()
        .find(|(code, _, _)| *code == action)
        .map_or(("Perubahan data", "biru"), |(_, label, tone)| (*label, *tone))
}

fn greeting(hour: i8) -> &'static str {
    match hour {
        4..=10 => "Selamat pagi",
        11..=14 => "Selamat siang",
        15..=17 => "Selamat sore",
        _ => "Selamat malam",
    }
}

#[laravel::auth::page(home)]
pub async fn show(Authenticated(admin): Authenticated<Admin>) -> laravel::Result<Page> {
    let now = laravel::now().timestamp();
    let week_ago = now - (7 * 24).hours();
    let day_ago = now - 24.hours();

    let counts = db::query!(
        "SELECT
           (SELECT count(*) FROM tbm_seller_profiles WHERE deleted_at IS NULL AND verification_status = 'TERVERIFIKASI') AS verified,
           (SELECT count(*) FROM tbm_seller_profiles WHERE deleted_at IS NULL AND verification_status = 'TERVERIFIKASI' AND verified_at >= {week_ago}) AS verified_week,
           (SELECT count(*) FROM tbm_seller_profiles WHERE deleted_at IS NULL AND verification_status = 'MENUNGGU_VERIFIKASI') AS pending,
           (SELECT count(*) FROM tbm_seller_profiles WHERE deleted_at IS NULL AND verification_status = 'MENUNGGU_VERIFIKASI' AND submitted_at < {day_ago}) AS pending_overdue,
           (SELECT count(*) FROM tbm_seller_profiles WHERE deleted_at IS NULL AND verification_status = 'NONAKTIF') AS inactive,
           (SELECT count(*) FROM tbm_seller_profiles WHERE deleted_at IS NULL) AS sellers,
           (SELECT count(*) FROM tbm_users u WHERE u.deleted_at IS NULL AND NOT EXISTS (SELECT 1 FROM tbm_seller_profiles s WHERE s.user_id = u.id AND s.deleted_at IS NULL)) AS buyers,
           (SELECT count(*) FROM tbm_users u WHERE u.deleted_at IS NULL AND u.created_at >= {week_ago} AND NOT EXISTS (SELECT 1 FROM tbm_seller_profiles s WHERE s.user_id = u.id AND s.deleted_at IS NULL)) AS buyers_week,
           (SELECT count(*) FROM tbm_seller_profiles WHERE deleted_at IS NULL AND created_at >= {week_ago}) AS signups_week,
           (SELECT count(*) FROM tbm_seller_profiles WHERE deleted_at IS NULL AND created_at >= {week_ago} AND registration_channel = 'ADMIN') AS signups_week_admin,
           (SELECT count(*) FROM tbm_seller_profiles WHERE deleted_at IS NULL AND created_at >= {week_ago} AND registration_channel = 'MANDIRI') AS signups_week_self,
           (SELECT count(*) FROM tbm_seller_profiles WHERE deleted_at IS NULL AND submitted_at IS NOT NULL AND verified_at >= {week_ago} AND verified_at - submitted_at <= interval '24 hours') AS verified_within_day,
           (SELECT count(*) FROM tbm_seller_profiles WHERE deleted_at IS NULL AND submitted_at IS NOT NULL AND verified_at >= {week_ago}) AS verified_reviewed"
    )
    .select_one_as::<Counts>()
    .await?
    .ok_or_else(|| laravel::Error::msg("dashboard counts returned no row"))?;

    let queue = pending_queue(4).await?;
    let selling = crate::services::selling_sessions::counts(week_ago).await?;
    let pins = crate::services::selling_sessions::pins(500).await?;
    let no_products = db::query!(
        "SELECT count(*) FROM tbm_seller_profiles s
         WHERE s.deleted_at IS NULL AND s.verification_status = 'TERVERIFIKASI'
           AND NOT EXISTS (SELECT 1 FROM tbm_products p WHERE p.seller_profile_id = s.id AND p.deleted_at IS NULL)"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    let zone = support::zone(admin.timezone);
    let local_now = zone.local(now);
    let start_of_day = local_now
        .start_of_day()
        .map_or(now - 24.hours(), |start| start.timestamp());

    let actions: Vec<&str> = ACTIVITY.iter().map(|(code, _, _)| *code).collect();
    let activity = db::query!(
        "SELECT a.action, s.business_name, ad.name AS admin_name, a.changes ->> 'summary' AS summary,
                a.created_at
         FROM tbh_audit_logs a
         LEFT JOIN tbm_seller_profiles s ON a.subject_type = 'seller_profile' AND s.id = a.subject_id
         LEFT JOIN tbm_admins ad ON a.actor_type = 'ADMIN' AND ad.id = a.actor_id
         WHERE a.created_at >= {start_of_day}
           AND a.action IN ({...actions})
         ORDER BY a.created_at DESC, a.id DESC
         LIMIT 8"
    )
    .select_as::<ActivityRow>()
    .await?
    .into_iter()
    .map(|row| {
        let (label, tone) = activity_text(&row.action);
        Activity { row, label, tone }
    })
    .collect::<Vec<_>>();

    Ok(inertia::render(
        "Admin/Dashboard",
        props! {
            greeting => greeting(local_now.hour()),
            counts,
            queue,
            selling,
            no_products,
            pins,
            activity,
            now => now,
            zone => support::zone_json(admin.timezone),
            rings => json!({
                "completion": null,
                "active_sellers": if counts.verified > 0 {
                    json!((selling.active_week * 100) / counts.verified)
                } else {
                    json!(null)
                },
                "active_sellers_of": { "active": selling.active_week, "verified": counts.verified },
                "verified_within_day": if counts.verified_reviewed > 0 {
                    json!((counts.verified_within_day * 100) / counts.verified_reviewed)
                } else {
                    json!(null)
                },
            }),
        },
    ))
}
