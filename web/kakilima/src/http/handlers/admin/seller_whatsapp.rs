//! §8.1: the Admin opens wa.me from the browser; the click is recorded here.

use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::http::handlers::admin::{sellers::find_profile, support};
use crate::models::Admin;
use crate::services::audit::{self, Subject};

pub async fn store(
    Authenticated(admin): Authenticated<Admin>,
    Params(id): Params<u64>,
    request: Request,
) -> laravel::Result<Redirect> {
    let profile = find_profile(id).await?;
    audit::admin(
        admin.id,
        "seller.whatsapp_link_opened",
        Some(Subject::new("seller_profile", profile.id)),
        None,
        Some(&support::ip(&request)),
    )
    .await?;

    Ok(Redirect::back())
}
