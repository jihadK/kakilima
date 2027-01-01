//! W05 "Hentikan sesi" (KPT-145): S4 by an Admin, the stall stays active.

use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::http::handlers::admin::sellers::find_profile;
use crate::http::handlers::admin::support;
use crate::models::Admin;
use crate::services::lapak::Rejection;
use crate::services::selling_sessions;

#[laravel::input]
#[validate(authenticated)]
pub struct Stop {
    #[validate(max_length(255).message("Catatan maksimal 255 karakter."), label = "catatan")]
    note: Option<String>,
}

pub async fn destroy(
    Authenticated(admin): Authenticated<Admin>,
    Params(id): Params<u64>,
    form: ValidRequest<Stop>,
) -> laravel::Result<Redirect> {
    let profile = find_profile(id).await?;
    let ip = support::ip(form.request());
    match selling_sessions::stop_by_admin(profile.id, profile.user_id, admin.id, form.note.as_deref(), Some(&ip))
        .await?
    {
        Ok(_) => support::toast(format!(
            "Sesi {} dihentikan. Pedagang sudah diberi tahu.",
            profile.business_name
        ))?,
        // SPEC W05: an already ended session is information, not an error.
        Err(Rejection::Conflict { code, message }) => {
            support::problem(code, &message)?;
            laravel::inertia::flash("toast", serde_json::json!({ "kind": "info", "message": message }))?;
        }
        Err(rejection) => return support::reject(rejection, "Lapak ini sudah dihapus."),
    }
    Ok(Redirect::back())
}
