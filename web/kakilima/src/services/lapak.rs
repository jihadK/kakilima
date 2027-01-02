//! Shared pieces of the PLAN-02a Admin services (W13–W15): the rejection type the handlers turn
//! into responses, the merged `LAPAK_DIPERBARUI_ADMIN` notification (KPT-147), the "Diubah Admin"
//! marks (KPT-160), and the change log read from `tbh_audit_logs`.

use std::collections::HashMap;

use laravel::db;
use laravel::model::create;
use laravel::time::{SignedDuration, Timestamp};
use serde::Serialize;
use serde_json::{Value as Json, json};

use crate::config::lapak::Lapak;
use crate::models::{ClientApp, Notification};
use crate::services::audit::{self, Subject};

/// KPT-160: the "Diubah Admin" mark disappears after this many days.
pub const ADMIN_MARK_DAYS: i64 = 7;

/// `LAPAK_DIPERBARUI_ADMIN` (§8).
pub const CHANGE_KIND: &str = "LAPAK_DIPERBARUI_ADMIN";
const CHANGE_TITLE: &str = "Lapak Anda diperbarui Admin";

/// Why a write was refused. Handlers map these to Inertia errors / flash (see
/// `http::handlers::admin::support::reject`); the codes are the API's (PLAN-02 §7.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rejection {
    /// 422 `DATA_TIDAK_VALID`, one message per field.
    Invalid(Vec<(String, String)>),
    /// 422 `BATAS_TERCAPAI`.
    Limit(String),
    /// 409: `DATA_BERUBAH`, `TEMPAT_SEDANG_DIPAKAI`, `SESI_TIDAK_AKTIF`.
    Conflict { code: &'static str, message: String },
    /// 404 `TIDAK_DITEMUKAN` (missing, deleted, or another stall's item).
    NotFound,
}

impl Rejection {
    pub fn field(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Invalid(vec![(field.into(), message.into())])
    }

    pub fn changed() -> Self {
        Self::Conflict {
            code: crate::domain::version::CODE,
            message: crate::domain::version::MESSAGE.to_owned(),
        }
    }
}

pub type Outcome<T> = Result<T, Rejection>;

/// Which part of the stall an Admin changed (the notification names them).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Area {
    Products,
    Spots,
    Settings,
}

impl Area {
    const ALL: [Self; 3] = [Self::Products, Self::Spots, Self::Settings];

    fn label(self) -> &'static str {
        match self {
            Self::Products => "dagangan",
            Self::Spots => "tempat mangkal",
            Self::Settings => "pengaturan lapak",
        }
    }

    fn screen(self) -> &'static str {
        match self {
            Self::Products => "SELLER_PRODUCTS",
            Self::Spots => "SELLER_SPOTS",
            Self::Settings => "SELLER_SETTINGS",
        }
    }
}

/// "Admin mengubah dagangan dan tempat mangkal."
fn change_body(areas: &[Area]) -> String {
    let labels: Vec<&str> = Area::ALL
        .iter()
        .filter(|area| areas.contains(area))
        .map(|area| area.label())
        .collect();
    let list = match labels.as_slice() {
        [] => "lapak Anda".to_owned(),
        [one] => (*one).to_owned(),
        [init @ .., last] => format!("{} dan {last}", init.join(", ")),
    };
    format!("Admin mengubah {list}.")
}

fn areas_in(body: &str) -> Vec<Area> {
    Area::ALL
        .into_iter()
        .filter(|area| body.contains(area.label()))
        .collect()
}

fn change_target(areas: &[Area]) -> Json {
    let screen = match areas {
        [one] => one.screen(),
        _ => "SELLER_HOME",
    };
    json!({ "screen": screen, "id": null })
}

#[derive(Debug, db::FromRow)]
struct OpenNotice {
    id: String,
    body: String,
}

/// KPT-147: one inbox row (and, once FCM exists, one push) per window. A change inside the window
/// of the latest row merges into that row's text instead of creating another. Call inside the
/// transaction of the change.
pub async fn notify_change(user_id: u64, area: Area) -> laravel::Result<()> {
    let minutes = i64::from(Lapak::current().admin_change_notify_minutes);
    let since = laravel::now().timestamp() - SignedDuration::from_mins(minutes);
    let user = i64::try_from(user_id).unwrap_or_default();

    let open = db::query!(
        "SELECT id::text AS id, body FROM tbr_notifications
         WHERE user_id = {user} AND app = 'MERCHANT' AND kind = {CHANGE_KIND} AND created_at >= {since}
         ORDER BY created_at DESC
         LIMIT 1
         FOR UPDATE"
    )
    .select_one_as::<OpenNotice>()
    .await?;

    match open {
        Some(notice) => {
            let mut areas = areas_in(&notice.body);
            if !areas.contains(&area) {
                areas.push(area);
                let body = change_body(&areas);
                let target = change_target(&areas);
                let id = notice.id;
                db::query!(
                    "UPDATE tbr_notifications SET body = {body}, target = {target}::jsonb
                     WHERE id = {id}::uuid"
                )
                .update()
                .await?;
            }
        }
        None => {
            create!(Notification {
                user_id: user_id,
                app: ClientApp::Merchant,
                kind: CHANGE_KIND,
                title: CHANGE_TITLE,
                body: change_body(&[area]),
                target: Some(change_target(&[area])),
            })
            .await?;
        }
    }
    Ok(())
}

/// W13/W15 banner (KPT-147): when the last merged notification was created and the earliest time
/// a new one may be created.
#[derive(Debug, Clone, Serialize)]
pub struct NotifyState {
    pub last_at: Option<Timestamp>,
    pub next_at: Option<Timestamp>,
    pub window_minutes: u32,
}

pub async fn notify_state(user_id: u64) -> laravel::Result<NotifyState> {
    let user = i64::try_from(user_id).unwrap_or_default();
    let minutes = Lapak::current().admin_change_notify_minutes;
    let last_at = db::query!(
        "SELECT max(created_at) FROM tbr_notifications
         WHERE user_id = {user} AND app = 'MERCHANT' AND kind = {CHANGE_KIND}"
    )
    .scalar::<Option<Timestamp>>()
    .await?
    .flatten();
    let next_at = last_at
        .map(|at| at + SignedDuration::from_mins(i64::from(minutes)))
        .filter(|at| *at > laravel::now().timestamp());
    Ok(NotifyState {
        last_at,
        next_at,
        window_minutes: minutes,
    })
}

/// One audit row for an Admin change to a stall. `changes.summary` is the sentence the change log
/// shows; `item_key`/`item_id` (e.g. `product_id`) tie the row to the item for the marks.
pub struct Change<'a> {
    pub admin_id: u64,
    pub profile_id: u64,
    pub action: &'a str,
    pub summary: String,
    pub item: Option<(&'a str, u64)>,
    pub details: Json,
    pub ip: Option<&'a str>,
}

pub async fn record(change: Change<'_>) -> laravel::Result<()> {
    let mut changes = match change.details {
        Json::Object(map) => map,
        Json::Null => serde_json::Map::new(),
        other => {
            let mut map = serde_json::Map::new();
            map.insert("details".to_owned(), other);
            map
        }
    };
    changes.insert("summary".to_owned(), Json::String(change.summary));
    if let Some((key, id)) = change.item {
        changes.insert(key.to_owned(), json!(id));
    }
    audit::admin(
        change.admin_id,
        change.action,
        Some(Subject::new("seller_profile", change.profile_id)),
        Some(Json::Object(changes)),
        change.ip,
    )
    .await
}

/// KPT-160 "Diubah Admin": who and when, for the latest change of an item.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct AdminMark {
    pub by: Option<String>,
    pub at: Timestamp,
}

#[derive(Debug, db::FromRow)]
struct MarkRow {
    item_id: i64,
    actor_type: String,
    actor_name: Option<String>,
    created_at: Timestamp,
}

/// Latest audit row per item (`changes->>item_key`) among the actions starting with one of
/// `action_prefixes`, kept only when an Admin made it
/// within [`ADMIN_MARK_DAYS`] (a later change by the merchant clears it, KPT-160).
pub async fn admin_marks(
    profile_id: u64,
    item_key: &str,
    action_prefixes: &[&str],
) -> laravel::Result<HashMap<i64, AdminMark>> {
    let profile = i64::try_from(profile_id).unwrap_or_default();
    let patterns: Vec<String> = action_prefixes.iter().map(|prefix| format!("{prefix}%")).collect();
    let since = laravel::now().timestamp() - SignedDuration::from_hours(24 * ADMIN_MARK_DAYS);
    let rows = db::query!(
        "SELECT DISTINCT ON (item_id) item_id, actor_type, actor_name, created_at FROM (
             SELECT (a.changes ->> {item_key})::bigint AS item_id, a.actor_type, ad.name AS actor_name,
                    a.created_at, a.id
             FROM tbh_audit_logs a
             LEFT JOIN tbm_admins ad ON a.actor_type = 'ADMIN' AND ad.id = a.actor_id
             WHERE a.subject_type = 'seller_profile' AND a.subject_id = {profile}
               AND a.action LIKE ANY (ARRAY[{...patterns}]::text[]) AND (a.changes ->> {item_key}) IS NOT NULL
         ) x
         ORDER BY item_id, created_at DESC, id DESC"
    )
    .select_as::<MarkRow>()
    .await?;
    Ok(rows
        .into_iter()
        .filter(|row| row.actor_type == "ADMIN" && row.created_at >= since)
        .map(|row| {
            (
                row.item_id,
                AdminMark {
                    by: row.actor_name,
                    at: row.created_at,
                },
            )
        })
        .collect())
}

/// `<ChangeLog>` row.
#[derive(Debug, Clone, Serialize, db::FromRow)]
pub struct LogEntry {
    pub action: String,
    /// `ADMIN` / `USER` (merchant) / `SISTEM`.
    pub actor_type: String,
    pub actor_name: Option<String>,
    pub summary: Option<String>,
    pub changes: Option<Json>,
    pub created_at: Timestamp,
}

/// The latest `limit` audit rows of the stall whose action starts with one of `prefixes`.
pub async fn change_log(profile_id: u64, prefixes: &[&str], limit: i64) -> laravel::Result<Vec<LogEntry>> {
    let profile = i64::try_from(profile_id).unwrap_or_default();
    let patterns: Vec<String> = prefixes.iter().map(|prefix| format!("{prefix}%")).collect();
    db::query!(
        "SELECT a.action, a.actor_type, ad.name AS actor_name, a.changes ->> 'summary' AS summary,
                a.changes, a.created_at
         FROM tbh_audit_logs a
         LEFT JOIN tbm_admins ad ON a.actor_type = 'ADMIN' AND ad.id = a.actor_id
         WHERE a.subject_type = 'seller_profile' AND a.subject_id = {profile}
           AND a.action LIKE ANY (ARRAY[{...patterns}]::text[])
         ORDER BY a.created_at DESC, a.id DESC
         LIMIT {limit}"
    )
    .select_as::<LogEntry>()
    .await
}

/// `SELECT … FOR UPDATE` on the stall row: serialises Admin/merchant writes that check a limit or
/// the running session, so two requests cannot both pass the check.
pub async fn lock_profile(profile_id: u64) -> laravel::Result<()> {
    let id = i64::try_from(profile_id).unwrap_or_default();
    db::query!("SELECT id FROM tbm_seller_profiles WHERE id = {id} FOR UPDATE")
        .scalar::<i64>()
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_body_names_each_area_once_in_a_fixed_order() {
        assert_eq!(change_body(&[Area::Products]), "Admin mengubah dagangan.");
        assert_eq!(
            change_body(&[Area::Settings, Area::Products]),
            "Admin mengubah dagangan dan pengaturan lapak."
        );
        assert_eq!(
            change_body(&[Area::Spots, Area::Settings, Area::Products]),
            "Admin mengubah dagangan, tempat mangkal dan pengaturan lapak."
        );
        assert_eq!(
            areas_in(&change_body(&[Area::Spots, Area::Products])),
            vec![Area::Products, Area::Spots]
        );
        assert_eq!(change_target(&[Area::Spots])["screen"], "SELLER_SPOTS");
        assert_eq!(change_target(&[Area::Spots, Area::Products])["screen"], "SELLER_HOME");
    }
}
