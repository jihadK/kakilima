//! The signed-in account as the apps see it: E04 `Me` (also `user` in E02) and E05 name change.

use jiff::tz::TimeZone;
use laravel::model::update;
use serde::Serialize;
use serde_json::{Value as Json, json};

use crate::domain::app::Scope;
use crate::domain::seller::{self as rules, RegistrationChannel as RulesChannel};
use crate::domain::timezone::{self, SellerTimezone as Zone};
use crate::models::{
    AccessToken, Category, ClientApp, Notification, RegistrationChannel, SellerProfile, SellerTimezone, User,
    VerificationStatus,
};
use crate::services::{media, sellers};

/// E04 `Me` for `user` signed in with `token`; times in the phone's zone (`X-Timezone`).
pub async fn me(user: &User, token: &AccessToken, zone: &TimeZone) -> laravel::Result<Json> {
    let scope = Scope::parse(&token.scope).unwrap_or(Scope::Pembeli);
    let profile = SellerProfile::query()
        .filter(SellerProfile::user_id.eq(user.id))
        .filter(SellerProfile::deleted_at.is_null())
        .first()
        .await?;
    let mut roles = vec!["PEMBELI"];
    let seller = match &profile {
        Some(profile) => {
            roles.push("PEDAGANG");
            seller_summary(profile).await?
        }
        None => Json::Null,
    };
    let app = match scope {
        Scope::Pembeli => ClientApp::Customer,
        Scope::Pedagang => ClientApp::Merchant,
    };
    let unread = Notification::query()
        .filter(Notification::user_id.eq(user.id))
        .filter(Notification::app.eq(app))
        .filter(Notification::read_at.is_null())
        .count()
        .await?;

    Ok(json!({
        "id": user.id,
        "name": user.name,
        "phone": user.phone,
        "roles": roles,
        "token_scope": scope.code(),
        "token_expires_at": timezone::format_in(token.expires_at, zone),
        "seller": seller,
        "unread_notifications": unread,
    }))
}

/// `SellerSummary` (E04 `seller`).
async fn seller_summary(profile: &SellerProfile) -> laravel::Result<Json> {
    let category = Category::query()
        .filter(Category::id.eq(profile.category_id))
        .first()
        .await?;
    let status = rules::VerificationStatus::parse(&code(&profile.verification_status))
        .unwrap_or(rules::VerificationStatus::MenungguVerifikasi);
    let seller_type = rules::SellerType::parse(&code(&profile.seller_type)).unwrap_or(rules::SellerType::Keliling);
    let selling = rules::SellingStatus::parse(&code(&profile.selling_status)).unwrap_or_default();
    let channel = match profile.registration_channel {
        RegistrationChannel::Admin => RulesChannel::Admin,
        RegistrationChannel::Mandiri => RulesChannel::Mandiri,
    };
    let status_reason = match (&profile.verification_status, &profile.status_reason_code) {
        (VerificationStatus::Ditolak, Some(reason)) => reason_json("VERIFIKASI_TOLAK", reason, profile).await?,
        (VerificationStatus::Nonaktif, Some(reason)) => reason_json("PEDAGANG_NONAKTIF", reason, profile).await?,
        _ => Json::Null,
    };
    let zone = match profile.timezone {
        SellerTimezone::Wib => Zone::Wib,
        SellerTimezone::Wita => Zone::Wita,
        SellerTimezone::Wit => Zone::Wit,
    };

    Ok(json!({
        "id": profile.id,
        "business_name": profile.business_name,
        "category": {
            "id": profile.category_id,
            "name": category.map(|category| category.name).unwrap_or_default(),
        },
        "seller_type": seller_type.code(),
        "seller_type_label": seller_type.label(),
        "registration_channel": channel.code(),
        "verification_status": status.code(),
        "verification_label": status.label(),
        "status_reason": status_reason,
        "selling_status": selling.code(),
        "can_start_selling": status.can_start_selling(),
        "show_welcome": rules::show_welcome(channel, profile.welcome_seen_at.is_some()),
        "stall_photo_url": media::url(profile.stall_photo_public_path.as_deref()).await?,
        "timezone": zone.iana(),
        "timezone_label": zone.label(),
        "show_contact": profile.show_contact,
        "delivery_enabled": profile.delivery_enabled,
        "delivery_available_now": profile.delivery_available_now,
    }))
}

async fn reason_json(group: &str, reason: &str, profile: &SellerProfile) -> laravel::Result<Json> {
    Ok(json!({
        "code": reason,
        "label": sellers::reason_label(group, reason).await?,
        "note": profile.status_note,
    }))
}

/// The SCREAMING_SNAKE code a model enum is stored as.
fn code(value: &impl Serialize) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// E05: the name is already tidied and checked by `crate::domain::name`.
pub async fn rename(user: &mut User, name: String) -> laravel::Result<()> {
    update!(user { name: Some(name) }).await?;
    Ok(())
}
