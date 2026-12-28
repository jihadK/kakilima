//! W07 accounts: list and detail.

use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::json;

use crate::http::handlers::admin::{sellers::phone_term, support};
use crate::models::{DeviceToken, SellerProfile, User};
use crate::services::sellers as seller_service;

#[laravel::query]
#[derive(Serialize)]
pub struct UserFilters {
    #[validate(max_length(60))]
    q: Option<String>,
    #[validate(one_of(["PEMBELI", "PEDAGANG"]))]
    role: Option<String>,
    #[validate(one_of(["AKTIF", "NONAKTIF"]))]
    status: Option<String>,
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct UserRow {
    id: i64,
    name: Option<String>,
    phone: String,
    created_at: Timestamp,
    last_login_at: Option<Timestamp>,
    deactivated_at: Option<Timestamp>,
    seller_id: Option<i64>,
    seller_status: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct UserItem {
    #[serde(flatten)]
    row: UserRow,
    phone_display: String,
}

pub async fn index(Query(filters): Query<UserFilters>) -> laravel::Result<Page> {
    let q = filters.q.as_deref().map(str::trim).filter(|q| !q.is_empty());
    let phone = q.and_then(phone_term);

    let mut query = db::table("tbm_users as u")
        .left_join(
            "tbm_seller_profiles as s",
            col("s.user_id").eq(col("u.id")) & col("s.deleted_at").is_null(),
        )
        .select([
            "u.id",
            "u.name",
            "u.phone",
            "u.created_at",
            "u.last_login_at",
            "u.deactivated_at",
            "s.id as seller_id",
            "s.verification_status as seller_status",
        ])
        .filter(col("u.deleted_at").is_null())
        .filter(db::any_present([
            col("u.name").contains_if_some(q),
            col("u.phone").contains_if_some(phone.as_deref()),
        ]));

    query = match filters.role.as_deref() {
        Some("PEDAGANG") => query.filter(col("s.id").is_not_null()),
        Some("PEMBELI") => query.filter(col("s.id").is_null()),
        _ => query,
    };
    query = match filters.status.as_deref() {
        Some("AKTIF") => query.filter(col("u.deactivated_at").is_null()),
        Some("NONAKTIF") => query.filter(col("u.deactivated_at").is_not_null()),
        _ => query,
    };

    let users = query
        .order_by(col("u.created_at").desc())
        .order_by(col("u.id").desc())
        .paginate::<UserRow>(20)
        .await?
        .with_query_string()
        .map(|row| UserItem {
            phone_display: support::phone_display(&row.phone),
            row,
        });

    Ok(inertia::render("Admin/Users/Index", props! { users, filters }))
}

pub async fn find_user(id: u64) -> laravel::Result<User> {
    User::query()
        .filter(User::id.eq(id))
        .filter(User::deleted_at.is_null())
        .first()
        .await?
        .or_abort(404)
}

pub async fn show(Params(id): Params<u64>) -> laravel::Result<Page> {
    let user = find_user(id).await?;
    let seller = SellerProfile::query()
        .filter(SellerProfile::user_id.eq(user.id))
        .filter(SellerProfile::deleted_at.is_null())
        .first()
        .await?
        .map(|profile| {
            json!({
                "id": profile.id,
                "business_name": profile.business_name,
                "status": profile.verification_status,
            })
        });
    let devices = DeviceToken::query()
        .filter(DeviceToken::user_id.eq(user.id))
        .order_by(DeviceToken::last_seen_at.desc())
        .get()
        .await?
        .into_iter()
        .map(|device| {
            json!({
                "app": device.app,
                "device_name": device.device_name,
                "platform": device.platform,
                "last_seen_at": device.last_seen_at,
            })
        })
        .collect::<Vec<_>>();
    let now = laravel::now().timestamp();
    let pending_phone = match (&user.pending_phone, user.pending_phone_expires_at) {
        (Some(phone), Some(expires_at)) if expires_at > now => Some(json!({
            "phone_display": support::phone_display(phone),
            "expires_at": expires_at,
        })),
        _ => None,
    };
    let reason_label = match &user.deactivated_reason_code {
        Some(code) => Some(seller_service::reason_label("AKUN_NONAKTIF", code).await?),
        None => None,
    };
    let account = json!({
        "id": user.id,
        "name": user.name,
        "phone_display": support::phone_display(&user.phone),
        "created_at": user.created_at,
        "last_login_at": user.last_login_at,
        "deactivated_at": user.deactivated_at,
        "deactivated_reason_label": reason_label,
        "deactivated_note": user.deactivated_note,
        "pending_phone": pending_phone,
    });
    let reasons = support::reason_items(seller_service::reason_options("AKUN_NONAKTIF").await?);

    Ok(inertia::render(
        "Admin/Users/Show",
        props! { account, seller, devices, reasons },
    ))
}
