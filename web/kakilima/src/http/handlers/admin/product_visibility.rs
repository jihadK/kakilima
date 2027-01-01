//! W13 "Sembunyikan" (PUT) / "Tampilkan lagi" (DELETE), AT2-08.

use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::http::handlers::admin::sellers::find_profile;
use crate::http::handlers::admin::support;
use crate::models::Admin;
use crate::services::catalog::{self, Actor};

#[laravel::input]
#[validate(authenticated)]
pub struct Hide {
    reason_code: Option<String>,
    note: Option<String>,
}

pub async fn update(
    Authenticated(admin): Authenticated<Admin>,
    Params((id, product_id)): Params<(u64, u64)>,
    form: ValidRequest<Hide>,
) -> laravel::Result<Redirect> {
    let profile = find_profile(id).await?;
    let ip = support::ip(form.request());
    let actor = Actor {
        admin_id: admin.id,
        ip: Some(&ip),
    };
    let reason = form.reason_code.as_deref().unwrap_or_default();
    match catalog::hide(&profile, product_id, reason, form.note.as_deref(), actor).await? {
        Ok(product) => {
            support::toast(format!("{} disembunyikan dari pembeli.", product.name))?;
            Ok(Redirect::back())
        }
        Err(rejection) => support::reject(rejection, catalog::NOT_FOUND_MESSAGE),
    }
}

pub async fn destroy(
    Authenticated(admin): Authenticated<Admin>,
    Params((id, product_id)): Params<(u64, u64)>,
    request: Request,
) -> laravel::Result<Redirect> {
    let profile = find_profile(id).await?;
    let ip = support::ip(&request);
    let actor = Actor {
        admin_id: admin.id,
        ip: Some(&ip),
    };
    match catalog::unhide(&profile, product_id, actor).await? {
        Ok(product) => {
            support::toast(format!("{} tampil lagi ke pembeli.", product.name))?;
            Ok(Redirect::back())
        }
        Err(rejection) => support::reject(rejection, catalog::NOT_FOUND_MESSAGE),
    }
}
