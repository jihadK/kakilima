//! W11 Admin accounts (SUPER_ADMIN only, enforced by the `super_admin` middleware).

use laravel::auth::Authenticated;
use laravel::hash;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::domain::name::{self, PERSON_NAME};
use crate::http::handlers::admin::support;
use crate::models::{Admin, AdminRole, SellerTimezone};
use crate::services::audit::{self, Subject};

pub async fn index(Authenticated(me): Authenticated<Admin>) -> laravel::Result<Page> {
    let admins = Admin::query()
        .order_by(Admin::role.desc())
        .order_by(Admin::name)
        .get()
        .await?;
    let active_supers = admins
        .iter()
        .filter(|admin| admin.role == AdminRole::SuperAdmin && admin.is_active)
        .count();
    let admins = admins
        .into_iter()
        .map(|admin| {
            let last_super = admin.role == AdminRole::SuperAdmin && admin.is_active && active_supers <= 1;
            json!({
                "id": admin.id,
                "name": admin.name,
                "email": admin.email,
                "role": admin.role,
                "is_active": admin.is_active,
                "must_change_password": admin.must_change_password,
                "last_login_at": admin.last_login_at,
                "is_me": admin.id == me.id,
                "is_last_super": last_super,
            })
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Admin/Admins/Index",
        props! { admins, zone => support::zone_json(me.timezone) },
    ))
}

/// A temporary password shown once; the account must replace it at first login.
fn temporary_password() -> String {
    laravel::str::random(12)
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewAdmin {
    #[validate(required, max_length(80), label = "nama")]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(120), unique(Admin::email).message("Email ini sudah dipakai akun Admin lain."), label = "email")]
    email: String,
    #[validate(required, one_of([AdminRole::Admin, AdminRole::SuperAdmin]), label = "peran")]
    role: AdminRole,
}

pub async fn store(Authenticated(me): Authenticated<Admin>, form: ValidRequest<NewAdmin>) -> laravel::Result<Redirect> {
    let Ok(name) = name::normalize(&form.name, PERSON_NAME) else {
        invalid!(name => "Nama 2–60 karakter.");
    };
    let password = temporary_password();
    let admin = create!(Admin {
        name: name.clone(),
        email: form.email.clone(),
        password: password.as_str(),
        role: form.role,
        must_change_password: true,
        timezone: SellerTimezone::Wib,
    })
    .await?;
    audit::admin(
        me.id,
        "admin.created",
        Some(Subject::new("admin", admin.id)),
        Some(json!({ "email": admin.email, "role": admin.role })),
        Some(&support::ip(form.request())),
    )
    .await?;
    inertia::flash(
        "temporary_password",
        json!({ "title": format!("Akun {name} dibuat"), "name": name, "password": password }),
    )?;

    Ok(Redirect::to("/admin/admins"))
}

async fn target(id: u64) -> laravel::Result<Admin> {
    Admin::find(id).await?.or_abort(404)
}

/// AT-26: a new hash logs the account out everywhere (session fingerprint check).
pub async fn reset_password(
    Authenticated(me): Authenticated<Admin>,
    Params(id): Params<u64>,
    request: Request,
) -> laravel::Result<Redirect> {
    let mut admin = target(id).await?;
    if admin.id == me.id {
        support::toast_error("Ganti sandi Anda sendiri lewat Profil saya.")?;
        return Ok(Redirect::to("/admin/admins"));
    }
    let password = temporary_password();
    let hashed = hash::make(&password).await?;
    update!(admin {
        password: hashed,
        remember_token: None,
        must_change_password: true,
        password_changed_at: Some(laravel::now().timestamp()),
    })
    .await?;
    audit::admin(
        me.id,
        "admin.password_reset",
        Some(Subject::new("admin", admin.id)),
        None,
        Some(&support::ip(&request)),
    )
    .await?;
    inertia::flash(
        "temporary_password",
        json!({ "title": format!("Sandi {} direset", admin.name), "name": admin.name, "password": password }),
    )?;

    Ok(Redirect::to("/admin/admins"))
}

pub async fn deactivate(
    Authenticated(me): Authenticated<Admin>,
    Params(id): Params<u64>,
    request: Request,
) -> laravel::Result<Redirect> {
    let mut admin = target(id).await?;
    if admin.id == me.id {
        support::toast_error("Tidak bisa menonaktifkan akun sendiri.")?;
        return Ok(Redirect::to("/admin/admins"));
    }
    if admin.role == AdminRole::SuperAdmin && admin.is_active {
        let active_supers = Admin::query()
            .filter(Admin::role.eq(AdminRole::SuperAdmin))
            .filter(Admin::is_active.eq(true))
            .count()
            .await?;
        if active_supers <= 1 {
            support::toast_error("Super Admin terakhir tidak bisa dinonaktifkan.")?;
            return Ok(Redirect::to("/admin/admins"));
        }
    }
    update!(admin {
        is_active: false,
        remember_token: None
    })
    .await?;
    audit::admin(
        me.id,
        "admin.deactivated",
        Some(Subject::new("admin", admin.id)),
        None,
        Some(&support::ip(&request)),
    )
    .await?;
    support::toast(format!("{} dinonaktifkan.", admin.name))?;

    Ok(Redirect::to("/admin/admins"))
}

pub async fn activate(
    Authenticated(me): Authenticated<Admin>,
    Params(id): Params<u64>,
    request: Request,
) -> laravel::Result<Redirect> {
    let mut admin = target(id).await?;
    update!(admin { is_active: true }).await?;
    audit::admin(
        me.id,
        "admin.activated",
        Some(Subject::new("admin", admin.id)),
        None,
        Some(&support::ip(&request)),
    )
    .await?;
    support::toast(format!("{} aktif kembali.", admin.name))?;

    Ok(Redirect::to("/admin/admins"))
}
