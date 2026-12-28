use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::SellerTimezone;

/// Akun portal Admin (`tbm_admins`), login sesi dengan email + sandi (PLAN-01 §6).
#[model(table = "tbm_admins")]
#[derive(Authenticatable)]
pub struct Admin {
    pub id: u64,
    pub name: String,
    pub email: String,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub role: AdminRole,
    #[default]
    pub is_active: bool,
    #[default]
    pub must_change_password: bool,
    pub password_changed_at: Option<Timestamp>,
    pub last_login_at: Option<Timestamp>,
    #[default]
    pub timezone: SellerTimezone,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AdminRole {
    SuperAdmin,
    Admin,
}

#[factory(Admin)]
pub struct AdminFactory;

impl AdminFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Admin> {
        create!(Admin {
            name: fake.name(),
            email: fake.unique().email().to_lowercase(),
            password: "password",
            role: AdminRole::Admin,
            must_change_password: false,
        })
    }

    pub fn super_admin(self) -> Self {
        self.state(|admin, _| admin.role(AdminRole::SuperAdmin))
    }
}
