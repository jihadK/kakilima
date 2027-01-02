//! W07 deactivate / activate an account (AT-08; reason group AKUN_NONAKTIF).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::http::handlers::admin::{support, users::find_user};
use crate::models::{AccessToken, Admin, DeviceToken, ReasonOption, SellerProfile, SellingStatus, User};
use crate::services::audit::{self, Subject};

#[laravel::input]
#[validate(authenticated)]
pub struct Deactivation {
    #[validate(required.message("Pilih alasan dari daftar."), max_length(40), label = "alasan")]
    reason_code: String,
    #[validate(max_length(255).message("Catatan maksimal 255 karakter."), label = "catatan")]
    note: Option<String>,
}

pub async fn destroy(
    Authenticated(admin): Authenticated<Admin>,
    Params(id): Params<u64>,
    form: ValidRequest<Deactivation>,
) -> laravel::Result<Redirect> {
    let user = find_user(id).await?;
    if user.deactivated_at.is_some() {
        support::toast_error("Akun ini sudah dinonaktifkan.")?;
        return Ok(Redirect::back());
    }
    let known = ReasonOption::query()
        .filter(ReasonOption::reason_group.eq("AKUN_NONAKTIF"))
        .filter(ReasonOption::code.eq(&form.reason_code))
        .filter(ReasonOption::is_active.eq(true))
        .exists()
        .await?;
    if !known {
        invalid!(reason_code => "Pilih alasan dari daftar.");
    }
    let note = form
        .note
        .as_deref()
        .map(str::trim)
        .filter(|note| !note.is_empty())
        .map(str::to_owned);
    if support::note_required(&form.reason_code, note.as_deref()) {
        invalid!(note => support::NOTE_REQUIRED);
    }

    let ip = support::ip(form.request());
    let reason_code = form.reason_code.clone();
    db::transaction(async |_| {
        update!(User::query().filter(User::id.eq(user.id)).filter(User::deactivated_at.is_null()) {
            deactivated_at: Some(laravel::now().timestamp()),
            deactivated_reason_code: Some(reason_code.clone()),
            deactivated_note: note.clone(),
            deactivated_by_admin_id: Some(admin.id),
        })
        .await?;
        // A deactivated account receives no push and is not shown selling (AT-08, BR-AKN-02).
        DeviceToken::query()
            .filter(DeviceToken::user_id.eq(user.id))
            .delete()
            .await?;
        // AT-08: every login token in both apps stops working at once.
        AccessToken::query()
            .filter(AccessToken::user_id.eq(user.id))
            .delete()
            .await?;
        update!(SellerProfile::query().filter(SellerProfile::user_id.eq(user.id)) {
            selling_status: SellingStatus::Offline,
        })
        .await?;
        audit::admin(
            admin.id,
            "user.deactivated",
            Some(Subject::new("user", user.id)),
            Some(json!({ "reason_code": reason_code, "note": note })),
            Some(&ip),
        )
        .await
    })
    .await?;
    support::toast("Akun dinonaktifkan.")?;

    Ok(Redirect::back())
}

pub async fn store(
    Authenticated(admin): Authenticated<Admin>,
    Params(id): Params<u64>,
    request: Request,
) -> laravel::Result<Redirect> {
    let mut user = find_user(id).await?;
    if user.deactivated_at.is_none() {
        return Ok(Redirect::back());
    }
    update!(user {
        deactivated_at: None,
        deactivated_reason_code: None,
        deactivated_note: None,
        deactivated_by_admin_id: None,
    })
    .await?;
    audit::admin(
        admin.id,
        "user.activated",
        Some(Subject::new("user", user.id)),
        None,
        Some(&support::ip(&request)),
    )
    .await?;
    support::toast("Akun aktif kembali.")?;

    Ok(Redirect::back())
}
