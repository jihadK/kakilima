//! W10 parameter history (append-only), filtered by parameter, Admin and date (Admin's zone).

use laravel::auth::Authenticated;
use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;
use serde_json::{Value as Json, json};

use crate::http::handlers::admin::{settings, support};
use crate::models::{Admin, Setting};

#[laravel::query]
#[derive(Serialize)]
pub struct HistoryFilters {
    #[validate(max_length(60))]
    code: Option<String>,
    admin: Option<u64>,
    from: Option<Date>,
    to: Option<Date>,
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct HistoryRow {
    id: i64,
    code: String,
    label: String,
    value_type: String,
    unit: Option<String>,
    #[db(json)]
    old_value: Json,
    #[db(json)]
    new_value: Json,
    reason: String,
    admin_name: String,
    created_at: Timestamp,
}

pub async fn index(
    Authenticated(admin): Authenticated<Admin>,
    Query(filters): Query<HistoryFilters>,
) -> laravel::Result<Page> {
    let zone = support::zone(admin.timezone);
    let start = filters.from.map(|date| zone.to_utc(date.at(0, 0, 0, 0)));
    let end = filters
        .to
        .and_then(|date| date.tomorrow().ok())
        .map(|date| zone.to_utc(date.at(0, 0, 0, 0)));

    let history = db::table("tbh_setting_histories as h")
        .join("tbs_settings as s", col("s.id").eq(col("h.setting_id")))
        .join("tbm_admins as a", col("a.id").eq(col("h.admin_id")))
        .select([
            "h.id",
            "s.code",
            "s.label",
            "s.value_type",
            "s.unit",
            "h.old_value",
            "h.new_value",
            "h.reason",
            "a.name as admin_name",
            "h.created_at",
        ])
        .filter(col("s.code").eq_if_some(filters.code.as_deref()))
        .filter(col("h.admin_id").eq_if_some(filters.admin))
        .when_some(start, |query, start| query.filter(col("h.created_at").ge(start)))
        .when_some(end, |query, end| query.filter(col("h.created_at").lt(end)))
        .order_by(col("h.created_at").desc())
        .order_by(col("h.id").desc())
        .paginate::<HistoryRow>(20)
        .await?
        .with_query_string()
        .map(|mut row| {
            row.old_value = settings::shown_value(&row.code, &row.old_value);
            row.new_value = settings::shown_value(&row.code, &row.new_value);
            row
        });

    let parameters = Setting::query()
        .order_by(Setting::code)
        .get()
        .await?
        .into_iter()
        .map(|setting| json!({ "code": setting.code, "label": setting.label }))
        .collect::<Vec<_>>();
    let admins = Admin::query()
        .order_by(Admin::name)
        .get()
        .await?
        .into_iter()
        .map(|admin| json!({ "id": admin.id, "name": admin.name }))
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Admin/Settings/History",
        props! { history, filters, parameters, admins, zone => support::zone_json(admin.timezone) },
    ))
}
