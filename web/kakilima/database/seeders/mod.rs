//! Seeder KAKI LIMA (PLAN-01 §10). Semua seeder di sini idempoten (upsert) dan hanya berisi
//! data master, sehingga aman dijalankan di produksi:
//!
//! - `laravel db:seed`        → `database`: kategori → alasan → parameter → admin awal
//! - `laravel db:seed areas`  → kode wilayah Kemendagri (besar, terpisah; lihat README.md)
//!
//! Data uji tidak boleh ditambahkan ke `database`. Pengecualian yang terpisah & opsional (hanya dev/staging,
//! tidak dipanggil `database`): `demo_cari`, `demo_sesi`, dan `demo_cari_volume` (PLAN-03 §10, DB3-3;
//! PLAN-02 §10).
use laravel::db::seeder;

mod admins;
mod areas;
mod categories;
mod demo_cari;
mod reason_options;
mod settings;

pub use admins::admins;
pub use areas::areas;
pub use categories::categories;
pub use demo_cari::{demo_cari, demo_cari_volume, demo_sesi};
pub use reason_options::reason_options;
pub use settings::settings;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    categories().await?;
    reason_options().await?;
    settings().await?;
    admins().await?;

    Ok(())
}
