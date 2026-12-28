use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::admin::support;
use crate::models::{Admin, AdminRole, SellerProfile, VerificationStatus};

pub struct HandleInertiaRequests;

fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect()
}

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let admin: Option<Admin> = request.user().await?;
        let pending = match &admin {
            Some(_) => {
                SellerProfile::query()
                    .filter(SellerProfile::verification_status.eq(VerificationStatus::MenungguVerifikasi))
                    .filter(SellerProfile::deleted_at.is_null())
                    .count()
                    .await?
            }
            None => 0,
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            auth => json!({
                "admin": admin.as_ref().map(|admin| json!({
                    "id": admin.id,
                    "name": admin.name,
                    "initials": initials(&admin.name),
                    "email": admin.email,
                    "role": admin.role,
                    "is_super": admin.role == AdminRole::SuperAdmin,
                    "zone": support::zone_json(admin.timezone),
                })),
            }),
            pending_verifications => pending,
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
