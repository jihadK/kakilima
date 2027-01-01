//! W13 drag order (E45): the full list of active products, top first.

use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::http::handlers::admin::sellers::find_profile;
use crate::http::handlers::admin::support;
use crate::models::Admin;
use crate::services::catalog::{self, Actor};
use crate::services::lapak::Rejection;

#[laravel::input]
#[validate(authenticated)]
pub struct Order {
    #[serde(default)]
    #[validate(max_items(1000))]
    ids: Vec<i64>,
}

pub async fn update(
    Authenticated(admin): Authenticated<Admin>,
    Params(id): Params<u64>,
    form: ValidRequest<Order>,
) -> laravel::Result<Redirect> {
    let profile = find_profile(id).await?;
    let ip = support::ip(form.request());
    let actor = Actor {
        admin_id: admin.id,
        ip: Some(&ip),
    };
    match catalog::reorder(&profile, &form.ids, actor).await? {
        Ok(()) => {
            support::toast("Urutan dagangan tersimpan.")?;
            Ok(Redirect::back())
        }
        // SPEC W13: an outdated list is a toast + reload, not a field error.
        Err(Rejection::Invalid(_)) => {
            support::problem("DATA_BERUBAH", catalog::ORDER_CHANGED_MESSAGE)?;
            support::toast_error(catalog::ORDER_CHANGED_MESSAGE)?;
            Ok(Redirect::back())
        }
        Err(rejection) => support::reject(rejection, catalog::NOT_FOUND_MESSAGE),
    }
}
