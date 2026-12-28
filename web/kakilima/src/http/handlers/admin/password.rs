//! W01 "Buat kata sandi baru": accounts with a temporary password change it before anything else.

use laravel::auth::{Auth, Authenticated};
use laravel::hash::{self, Password};
use laravel::inertia::{self, Page};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::admin::support;
use crate::models::Admin;
use crate::services::audit::{self, Subject};

pub async fn edit(Authenticated(admin): Authenticated<Admin>) -> laravel::Result<Response> {
    if !admin.must_change_password {
        return Ok(Redirect::to("/admin").into_response());
    }

    let page: Page = inertia::render("Admin/Auth/ChangePassword", ());
    Ok(page.into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewPassword {
    #[validate(
        required,
        password(min = 10).message("Kata sandi minimal 10 karakter."),
        confirmed.message("Ulangi kata sandi tidak sama."),
        label = "kata sandi baru"
    )]
    password: Password,
}

pub async fn update(auth: Auth<Admin>, form: ValidRequest<NewPassword>) -> laravel::Result<Redirect> {
    let Some(mut admin) = auth.user().await? else {
        return Ok(Redirect::to("/admin/login"));
    };

    if hash::check(&form.password, &admin.password).await {
        invalid!(password => "Kata sandi baru harus berbeda dengan sandi sementara.");
    }

    auth.update_password(&form.password).await?;
    update!(admin {
        must_change_password: false,
        password_changed_at: Some(laravel::now().timestamp()),
    })
    .await?;
    audit::admin(
        admin.id,
        "admin.password_changed",
        Some(Subject::new("admin", admin.id)),
        None,
        Some(&support::ip(form.request())),
    )
    .await?;
    support::toast("Kata sandi baru tersimpan.")?;

    Ok(Redirect::to("/admin"))
}
