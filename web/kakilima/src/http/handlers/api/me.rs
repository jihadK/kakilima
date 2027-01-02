//! `/api/v1/me` — E04 `getMe` and E05 `updateMe` (name only; the number changes through Admin,
//! AT-18).

use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::domain::name::{self, PERSON_NAME, PERSON_NAME_MESSAGE};
use crate::domain::timezone;
use crate::http::api_errors::coded_field;
use crate::http::guards::current_token;
use crate::models::User;
use crate::services::accounts;

pub async fn show(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Response> {
    let token = current_token(&request)?;
    let zone = timezone::display_zone(request.header("x-timezone"));

    Ok(Json(json!({ "data": accounts::me(&user, &token, &zone).await? })).into_response())
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateMe {
    #[validate(required.message("Nama wajib diisi, 2–60 huruf."), max_length(200).message("Nama wajib diisi, 2–60 huruf."))]
    name: String,
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    body: ValidRequest<UpdateMe>,
) -> laravel::Result<Response> {
    let Ok(name) = name::normalize(&body.name, PERSON_NAME) else {
        return Ok(coded_field(
            "DATA_TIDAK_VALID",
            "Periksa kembali isian Anda.",
            "name",
            PERSON_NAME_MESSAGE,
        ));
    };
    accounts::rename(&mut user, name).await?;
    let token = current_token(body.request())?;
    let zone = timezone::display_zone(body.request().header("x-timezone"));

    Ok(Json(json!({ "data": accounts::me(&user, &token, &zone).await? })).into_response())
}
