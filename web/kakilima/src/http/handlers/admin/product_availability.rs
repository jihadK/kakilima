//! W13 Tersedia/Habis switch (E43). No version check: the last tap wins (PLAN-02 §7.1).

use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::http::handlers::admin::sellers::find_profile;
use crate::http::handlers::admin::support;
use crate::models::Admin;
use crate::services::catalog::{self, Actor};

#[laravel::input]
#[validate(authenticated)]
pub struct Availability {
    #[serde(default)]
    is_available: bool,
}

pub async fn update(
    Authenticated(admin): Authenticated<Admin>,
    Params((id, product_id)): Params<(u64, u64)>,
    form: ValidRequest<Availability>,
) -> laravel::Result<Redirect> {
    let profile = find_profile(id).await?;
    let ip = support::ip(form.request());
    let actor = Actor {
        admin_id: admin.id,
        ip: Some(&ip),
    };
    match catalog::set_availability(&profile, product_id, form.is_available, actor).await? {
        Ok(_) => Ok(Redirect::back()),
        Err(rejection) => support::reject(rejection, catalog::NOT_FOUND_MESSAGE),
    }
}
