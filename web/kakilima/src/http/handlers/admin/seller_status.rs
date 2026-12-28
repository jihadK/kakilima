//! W05/W06 status actions: Approve (V3), Reject (V4), Deactivate (V6), Reactivate (V7).

use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::domain::seller::{Action, Reason, TransitionError};
use crate::http::handlers::admin::{sellers::find_profile, support};
use crate::models::Admin;
use crate::services::sellers::{self, ActionError};

#[laravel::input]
#[validate(authenticated)]
pub struct WithReason {
    #[validate(required.message("Pilih alasan dari daftar."), max_length(40), label = "alasan")]
    reason_code: String,
    #[validate(max_length(255).message("Catatan maksimal 255 karakter."), label = "catatan")]
    note: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NoInput {}

async fn run(
    admin: &Admin,
    id: u64,
    action: Action,
    reason: Option<Reason<'_>>,
    ip: &str,
    done: &str,
) -> laravel::Result<Redirect> {
    let profile = find_profile(id).await?;
    match sellers::apply(&profile, action, admin.id, reason, Some(ip)).await? {
        Ok(_) => support::toast(format!("{} {done}.", profile.business_name))?,
        Err(error @ (ActionError::UnknownReason | ActionError::Rule(TransitionError::ReasonRequired))) => {
            invalid!(reason_code => error.message());
        }
        Err(error @ ActionError::Rule(TransitionError::NoteTooLong)) => {
            invalid!(note => error.message());
        }
        Err(error) => support::toast_error(error.message())?,
    }
    Ok(Redirect::back())
}

async fn with_reason(
    admin: &Admin,
    id: u64,
    action: Action,
    form: &ValidRequest<WithReason>,
    done: &str,
) -> laravel::Result<Redirect> {
    let note = form.note.as_deref().map(str::trim).filter(|note| !note.is_empty());
    if support::note_required(&form.reason_code, note) {
        invalid!(note => support::NOTE_REQUIRED);
    }
    let reason = Reason {
        code: &form.reason_code,
        note,
    };
    run(admin, id, action, Some(reason), &support::ip(form.request()), done).await
}

pub async fn approve(
    Authenticated(admin): Authenticated<Admin>,
    Params(id): Params<u64>,
    form: ValidRequest<NoInput>,
) -> laravel::Result<Redirect> {
    run(
        &admin,
        id,
        Action::Approve,
        None,
        &support::ip(form.request()),
        "disetujui",
    )
    .await
}

pub async fn reject(
    Authenticated(admin): Authenticated<Admin>,
    Params(id): Params<u64>,
    form: ValidRequest<WithReason>,
) -> laravel::Result<Redirect> {
    with_reason(&admin, id, Action::Reject, &form, "ditolak").await
}

pub async fn deactivate(
    Authenticated(admin): Authenticated<Admin>,
    Params(id): Params<u64>,
    form: ValidRequest<WithReason>,
) -> laravel::Result<Redirect> {
    with_reason(&admin, id, Action::Deactivate, &form, "dinonaktifkan").await
}

pub async fn reactivate(
    Authenticated(admin): Authenticated<Admin>,
    Params(id): Params<u64>,
    form: ValidRequest<NoInput>,
) -> laravel::Result<Redirect> {
    run(
        &admin,
        id,
        Action::Reactivate,
        None,
        &support::ip(form.request()),
        "aktif kembali",
    )
    .await
}
