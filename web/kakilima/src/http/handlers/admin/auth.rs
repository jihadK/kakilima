//! W01 login and logout. Throttle: 5 failed attempts per 15 minutes per email + client network
//! (PLAN-01 §5.4); a successful login does not erase earlier failures from another browser.

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::model::update;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::admin::{dashboard, support};
use crate::models::Admin;
use crate::services::audit;

const WRONG_CREDENTIALS: &str = "Email atau kata sandi salah.";

fn login_limit() -> Limit {
    Limit::per(5, 15.minutes())
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("Admin/Auth/Login", ())
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email, max_length(120), label = "email")]
    email: String,
    #[validate(required, label = "kata sandi")]
    password: Password,
    #[serde(default)]
    remember: bool,
}

pub async fn store(auth: Auth<Admin>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let key = format!("admin-login:{}|{}", login.email, login.request().ip_network());
    let ip = support::ip(login.request());

    if let Err(wait) = rate_limit::check(&key, login_limit()).await? {
        let minutes = wait.retry_after().as_secs().div_ceil(60).max(1);
        invalid!(email => format!("Terlalu banyak percobaan masuk. Coba lagi dalam {minutes} menit."));
    }

    let Some(admin) = auth.validate(&login.email, &login.password).await? else {
        rate_limit::hit(&key, login_limit()).await?;
        invalid!(email => WRONG_CREDENTIALS);
    };

    if !admin.is_active {
        rate_limit::hit(&key, login_limit()).await?;
        invalid!(email => "Akun ini sudah dinonaktifkan. Hubungi Super Admin.");
    }

    auth.login(&admin).remember(login.remember).await?;

    let mut admin = admin;
    update!(admin {
        last_login_at: Some(laravel::now().timestamp())
    })
    .await?;
    audit::admin(admin.id, "admin.logged_in", None, None, Some(&ip)).await?;

    if admin.must_change_password {
        return Ok(Redirect::to("/admin/password"));
    }

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn destroy(auth: Auth<Admin>) -> laravel::Result<Redirect> {
    auth.logout_current_device().await?;
    inertia::clear_history()?;

    Ok(Redirect::to("/admin/login"))
}
