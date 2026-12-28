//! W04 live checks: who owns a number (AT-05) and the zone of a point (AT-15).

use laravel::prelude::*;
use serde_json::{Value, json};

use crate::domain::phone::Phone;
use crate::http::handlers::admin::support;
use crate::models::VerificationStatus;
use crate::services::sellers::{self, PhoneOwner};

#[laravel::query]
pub struct PhoneQuery {
    #[validate(max_length(20))]
    phone: Option<String>,
}

pub async fn show(Query(query): Query<PhoneQuery>) -> laravel::Result<Json<Value>> {
    let phone = match Phone::parse(query.phone.as_deref().unwrap_or_default()) {
        Ok(phone) => phone,
        Err(error) => return Ok(Json(json!({ "valid": false, "message": error.message() }))),
    };

    let owner = sellers::phone_owner(&phone).await?;
    let (level, message) = match &owner {
        PhoneOwner::New => ("ok", "Nomor baru, belum terdaftar.".to_owned()),
        PhoneOwner::Buyer { deactivated: true, .. } => (
            "error",
            "Akun nomor ini sedang dinonaktifkan. Aktifkan dulu di menu Pengguna.".to_owned(),
        ),
        PhoneOwner::Buyer { name, .. } => (
            "info",
            match name {
                Some(name) => format!("Nomor ini sudah terdaftar sebagai pembeli ({name}) — akan dijadikan pedagang."),
                None => "Nomor ini sudah terdaftar sebagai pembeli — akan dijadikan pedagang.".to_owned(),
            },
        ),
        PhoneOwner::Seller { status, .. } => (
            "error",
            format!(
                "Nomor ini sudah terdaftar sebagai pedagang (status {}):",
                crate::domain::seller::VerificationStatus::label(sellers::to_rules(*status))
            ),
        ),
    };

    Ok(Json(json!({
        "valid": true,
        "display": phone.local_display(),
        "level": level,
        "message": message,
        "owner": owner,
        "seller_url": match &owner {
            PhoneOwner::Seller { seller_id, .. } => Some(format!("/admin/sellers/{seller_id}")),
            _ => None,
        },
        "registrable": !matches!(owner, PhoneOwner::Seller { .. } | PhoneOwner::Buyer { deactivated: true, .. }),
        "status": match &owner {
            PhoneOwner::Seller { status, .. } => Some(*status),
            _ => None::<VerificationStatus>,
        },
    })))
}

#[laravel::query]
pub struct PointQuery {
    lat: Option<f64>,
    lng: Option<f64>,
}

pub async fn timezone(Query(query): Query<PointQuery>) -> laravel::Result<Json<Value>> {
    let (Some(lat), Some(lng)) = (query.lat, query.lng) else {
        return Ok(Json(json!({ "timezone": null })));
    };
    let zone = sellers::timezone_near(lat, lng).await?;
    Ok(Json(json!({ "timezone": support::zone_json(zone) })))
}
