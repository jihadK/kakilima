//! W07 "Ganti nomor HP" (AT-18): the new number waits 24 hours for the user to log in with it.
//! The Admin never sees an OTP; the API completes the change.

use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::domain::phone::Phone;
use crate::http::handlers::admin::{support, users::find_user};
use crate::models::{Admin, User};
use crate::services::audit::{self, Subject};

#[laravel::input]
#[validate(authenticated)]
pub struct PhoneChange {
    #[validate(required, max_length(20), label = "nomor HP baru")]
    phone: String,
}

fn masked(phone: &Phone) -> String {
    let national = phone.national();
    format!("•••• {}", &national[national.len().saturating_sub(4)..])
}

pub async fn store(
    Authenticated(admin): Authenticated<Admin>,
    Params(id): Params<u64>,
    form: ValidRequest<PhoneChange>,
) -> laravel::Result<Redirect> {
    let mut user = find_user(id).await?;
    let phone = match Phone::parse(&form.phone) {
        Ok(phone) => phone,
        Err(error) => invalid!(phone => error.message()),
    };
    if phone.as_str() == user.phone {
        invalid!(phone => "Nomor baru sama dengan nomor sekarang.");
    }
    let taken = User::query()
        .filter(User::id.ne(user.id))
        .filter(User::deleted_at.is_null())
        .filter(User::phone.eq(phone.as_str()) | User::pending_phone.eq(phone.as_str()))
        .exists()
        .await?;
    if taken {
        invalid!(phone => "Nomor ini sudah dipakai akun lain.");
    }

    update!(user {
        pending_phone: Some(phone.as_str().to_owned()),
        pending_phone_expires_at: Some(laravel::now().timestamp() + 24.hours()),
        pending_phone_set_by_admin_id: Some(admin.id),
    })
    .await?;
    audit::admin(
        admin.id,
        "user.phone_change_requested",
        Some(Subject::new("user", user.id)),
        Some(json!({ "pending_phone": masked(&phone) })),
        Some(&support::ip(form.request())),
    )
    .await?;
    support::toast("Menunggu pengguna masuk dengan nomor baru (24 jam).")?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(admin): Authenticated<Admin>,
    Params(id): Params<u64>,
    request: Request,
) -> laravel::Result<Redirect> {
    let mut user = find_user(id).await?;
    if user.pending_phone.is_none() {
        return Ok(Redirect::back());
    }
    update!(user {
        pending_phone: None,
        pending_phone_expires_at: None,
        pending_phone_set_by_admin_id: None,
    })
    .await?;
    audit::admin(
        admin.id,
        "user.phone_change_cancelled",
        Some(Subject::new("user", user.id)),
        None,
        Some(&support::ip(&request)),
    )
    .await?;
    support::toast("Ganti nomor dibatalkan.")?;

    Ok(Redirect::back())
}
