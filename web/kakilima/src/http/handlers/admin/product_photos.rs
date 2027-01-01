//! W13 "+ Foto" on a row: upload one or more photos without opening the panel.

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::http::handlers::admin::sellers::find_profile;
use crate::http::handlers::admin::support;
use crate::models::Admin;
use crate::services::catalog::{self, Actor};

#[laravel::input]
#[validate(authenticated)]
pub struct Photos {
    #[validate(
        min_items(1).message("Pilih foto dulu."),
        max_items(5).message("Foto paling banyak 5.")
    )]
    #[serde(default)]
    photos: Vec<UploadedFile>,
}

pub async fn store(
    Authenticated(admin): Authenticated<Admin>,
    Params((id, product_id)): Params<(u64, u64)>,
    form: ValidRequest<Photos>,
) -> laravel::Result<Redirect> {
    let profile = find_profile(id).await?;
    let ip = support::ip(form.request());
    let uploads = support::uploads(&form.photos).await?;
    let actor = Actor {
        admin_id: admin.id,
        ip: Some(&ip),
    };
    match catalog::add_photos(&profile, product_id, &uploads, actor).await? {
        Ok(product) => {
            support::toast(format!("Foto {} ditambahkan.", product.name))?;
            Ok(Redirect::back())
        }
        Err(rejection) => support::reject(rejection, catalog::NOT_FOUND_MESSAGE),
    }
}
