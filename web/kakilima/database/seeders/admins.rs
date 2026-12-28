use laravel::config::Section;
use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Admin, AdminRole};

/// Admin awal dari `.env` (PLAN-01 §10.2). Sandi tidak pernah ditulis di kode, dokumen, atau log;
/// struct ini sengaja tidak `Debug` agar sandi tidak ikut tercetak.
#[derive(Clone, Section)]
pub struct AdminSeed {
    #[env("ADMIN_SEED_NAME")]
    pub name: Option<String>,
    #[env("ADMIN_SEED_EMAIL")]
    pub email: Option<String>,
    #[env("ADMIN_SEED_PASSWORD")]
    pub password: Option<String>,
}

const MIN_PASSWORD_LENGTH: usize = 10;

/// Membuat SUPER_ADMIN awal bila email itu belum terdaftar. Wajib ganti sandi saat login
/// pertama (`must_change_password = true`). Bila akun sudah ada, tidak ada yang diubah
/// (sandi yang sudah diganti tidak ditimpa).
#[seeder]
pub async fn admins() -> laravel::Result<()> {
    let seed = laravel::config().section::<AdminSeed>().clone();

    let name = required(seed.name, "ADMIN_SEED_NAME")?;
    let email = required(seed.email, "ADMIN_SEED_EMAIL")?.to_lowercase();
    let password = seed.password.filter(|p| !p.is_empty());

    if !email.contains('@') {
        return Err(laravel::Error::msg("ADMIN_SEED_EMAIL bukan alamat email yang valid"));
    }

    if Admin::query().filter(Admin::email.eq(&email)).exists().await? {
        tracing::info!("admin awal sudah ada, dilewati");
        return Ok(());
    }

    let Some(password) = password else {
        return Err(laravel::Error::msg(
            "ADMIN_SEED_PASSWORD kosong: seeder admin awal ditolak",
        ));
    };

    if password.chars().count() < MIN_PASSWORD_LENGTH {
        return Err(laravel::Error::msg("ADMIN_SEED_PASSWORD minimal 10 karakter"));
    }

    create!(Admin {
        name,
        email,
        password: password.as_str(),
        role: AdminRole::SuperAdmin,
        must_change_password: true,
    })
    .await?;

    Ok(())
}

fn required(value: Option<String>, variable: &str) -> laravel::Result<String> {
    value
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty())
        .ok_or_else(|| laravel::Error::msg(format!("{variable} kosong: seeder admin awal ditolak")))
}
