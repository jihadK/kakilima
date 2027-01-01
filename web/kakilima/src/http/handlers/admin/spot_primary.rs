//! W14 "Jadikan utama" (AT2-15).

use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::http::handlers::admin::seller_spots::NOT_FOUND_MESSAGE;
use crate::http::handlers::admin::sellers::find_profile;
use crate::http::handlers::admin::support;
use crate::models::Admin;
use crate::services::spots::{self, Actor};

pub async fn update(
    Authenticated(admin): Authenticated<Admin>,
    Params((id, spot_id)): Params<(u64, u64)>,
    request: Request,
) -> laravel::Result<Redirect> {
    let profile = find_profile(id).await?;
    let ip = support::ip(&request);
    let actor = Actor {
        admin_id: admin.id,
        ip: Some(&ip),
    };
    match spots::make_primary(&profile, spot_id, actor).await? {
        Ok(spot) => {
            support::toast(format!("{} menjadi tempat utama.", spot.name))?;
            Ok(Redirect::back())
        }
        Err(rejection) => support::reject(rejection, NOT_FOUND_MESSAGE),
    }
}
