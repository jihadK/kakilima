//! W12 "Profil saya": name, zone, and password (AT-26: other devices are logged out).

use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::domain::name::{self, PERSON_NAME};
use crate::http::handlers::admin::support;
use crate::models::{Admin, SellerTimezone};
use crate::services::audit::{self, Subject};

pub async fn show(Authenticated(admin): Authenticated<Admin>) -> Page {
    inertia::render(
        "Admin/Profile/Show",
        props! {
            profile => json!({
                "name": admin.name,
                "email": admin.email,
                "role": admin.role,
                "timezone": admin.timezone,
            }),
        },
    )
}

#[laravel::input]
#[validate(authenticated)]
pub struct ProfileForm {
    #[validate(required, max_length(80), label = "nama")]
    name: String,
    #[validate(required, one_of([SellerTimezone::Wib, SellerTimezone::Wita, SellerTimezone::Wit]), label = "zona waktu")]
    timezone: SellerTimezone,
}

pub async fn update(
    Authenticated(mut admin): Authenticated<Admin>,
    form: ValidRequest<ProfileForm>,
) -> laravel::Result<Redirect> {
    let Ok(name) = name::normalize(&form.name, PERSON_NAME) else {
        invalid!(name => "Nama 2–60 karakter.");
    };
    let before = json!({ "name": admin.name, "timezone": admin.timezone });
    update!(admin {
        name: name.clone(),
        timezone: form.timezone
    })
    .await?;
    audit::admin(
        admin.id,
        "admin.profile_updated",
        Some(Subject::new("admin", admin.id)),
        Some(json!({ "before": before, "after": { "name": name, "timezone": form.timezone } })),
        Some(&support::ip(form.request())),
    )
    .await?;
    support::toast("Profil tersimpan.")?;

    Ok(Redirect::to("/admin/profile"))
}

#[laravel::input]
#[validate(authenticated)]
pub struct PasswordForm {
    #[validate(required, current_password.message("Kata sandi sekarang salah."), label = "kata sandi sekarang")]
    current_password: Password,
    #[validate(
        required,
        password(min = 10).message("Minimal 10 karakter."),
        confirmed.message("Tidak sama dengan kata sandi baru."),
        label = "kata sandi baru"
    )]
    password: Password,
}

pub async fn password(auth: Auth<Admin>, form: ValidRequest<PasswordForm>) -> laravel::Result<Redirect> {
    let Some(mut admin) = auth.user().await? else {
        return Ok(Redirect::to("/admin/login"));
    };
    auth.update_password(&form.password).await?;
    update!(admin {
        password_changed_at: Some(laravel::now().timestamp())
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
    support::toast("Kata sandi diganti. Perangkat lain sudah dikeluarkan.")?;

    Ok(Redirect::to("/admin/profile"))
}
