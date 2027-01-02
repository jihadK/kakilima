use laravel::model::{Faker, HasOne, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::SellerProfile;

/// Akun aplikasi HP (`tbm_users`); satu nomor HP = satu akun (BR-AMN-01).
#[model(table = "tbm_users")]
pub struct User {
    pub id: u64,
    pub phone: String,
    pub pending_phone: Option<String>,
    pub pending_phone_expires_at: Option<Timestamp>,
    pub pending_phone_set_by_admin_id: Option<u64>,
    pub name: Option<String>,
    pub phone_verified_at: Option<Timestamp>,
    pub last_login_at: Option<Timestamp>,
    pub deactivated_at: Option<Timestamp>,
    pub deactivated_reason_code: Option<String>,
    pub deactivated_note: Option<String>,
    pub deactivated_by_admin_id: Option<u64>,
    pub created_by_admin_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[has_one]
    pub seller_profile: HasOne<SellerProfile>,
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        let subscriber = fake.unique().number(100_000_000..=999_999_999);

        create!(User {
            phone: format!("+628{subscriber}"),
            name: fake.name(),
            phone_verified_at: laravel::now(),
        })
    }
}

/// App accounts sign in with an OTP and a token (`crate::http::guards::AppTokens`), never a
/// password or a session; the framework only needs the id.
impl laravel::auth::Authenticatable for User {
    type Id = u64;

    const LOGIN_FIELD: &'static str = "phone";

    fn auth_id(&self) -> u64 {
        self.id
    }

    fn auth_password(&self) -> Option<&laravel::hash::PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}
