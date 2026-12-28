//! Admin portal guards. `Authenticate` runs first; these add the account checks PLAN-01 §6 needs.

use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::lang;
use laravel::prelude::*;

use crate::models::{Admin, AdminRole};

/// The portal is Indonesian only, whatever the browser asks for.
#[middleware]
pub async fn indonesian(request: Request, next: Next) -> Response {
    lang::set_locale("id");

    next.run(request).await
}

/// Logs out deactivated accounts and sends accounts with a temporary password to W01's
/// change-password step before anything else.
#[middleware]
pub async fn active_admin(auth: Auth<Admin>, request: Request, next: Next) -> laravel::Result<Response> {
    let Some(admin) = auth.user().await? else {
        return Ok(next.run(request).await);
    };

    if !admin.is_active {
        auth.logout().await?;
        return Ok(Redirect::to("/admin/login")
            .with("status", "Akun Anda sudah dinonaktifkan. Hubungi Super Admin.")
            .into_response());
    }

    let path = request.path();
    let allowed_before_change = path == "/admin/password" || path == "/admin/logout";
    if admin.must_change_password && !allowed_before_change {
        return Ok(Redirect::to("/admin/password").into_response());
    }

    Ok(next.run(request).await)
}

/// SUPER_ADMIN only (W11, W09 changes). Enforced on the server, not only hidden in the menu.
#[middleware]
pub async fn super_admin(auth: Auth<Admin>, request: Request, next: Next) -> laravel::Result<Response> {
    let is_super = auth
        .user()
        .await?
        .is_some_and(|admin| admin.role == AdminRole::SuperAdmin);

    if !is_super {
        laravel::abort!(403, "Halaman ini khusus Super Admin.");
    }

    Ok(next.run(request).await)
}
