use laravel::console::{Console, command};

use crate::models::SellerProfile;
use crate::services::lapak::Rejection;
use crate::services::selling_sessions::{self, Simulation};

/// Start a pretend selling session for a stall (DU2-4, dev only; refused in production).
#[command("sesi:simulasi")]
#[allow(clippy::too_many_arguments)]
async fn simulate(
    /// Stall (`tbm_seller_profiles.id`).
    seller: u64,
    /// Mangkal at this spot id; without it the stall is Keliling.
    #[arg(long)]
    spot: Option<u64>,
    /// Keliling position, e.g. `--lat -7.7712 --lng 110.3778`.
    #[arg(long, allow_hyphen_values = true)]
    lat: Option<f64>,
    #[arg(long, allow_hyphen_values = true)] lng: Option<f64>,
    /// Status Istirahat instead of Berjualan.
    #[arg(long)]
    istirahat: bool,
    /// Minutes since the session started.
    #[arg(long, default_value_t = 30)]
    mulai: i64,
    /// Minutes since the last location (over `lokasi.sembunyi_menit` hides the pin).
    #[arg(long, default_value_t = 1)]
    lokasi: i64,
    /// Mangkal: minutes since leaving the spot's radius.
    #[arg(long)]
    keluar: Option<i64>,
    console: &mut Console,
) -> laravel::Result<u8> {
    if laravel::config().app.env.is_production() {
        console.error("sesi:simulasi tidak boleh dijalankan di produksi.");
        return Ok(1);
    }
    let Some(profile) = SellerProfile::find(seller).await? else {
        console.error(format!("Lapak #{seller} tidak ada."));
        return Ok(1);
    };
    let simulation = Simulation {
        spot_id: spot,
        position: lat.zip(lng),
        resting: istirahat,
        started_minutes_ago: mulai,
        location_minutes_ago: lokasi,
        left_spot_minutes_ago: keluar,
    };
    match selling_sessions::simulate(profile.id, profile.user_id, &simulation).await? {
        Ok(session_id) => {
            console.info(format!("Sesi #{session_id} berjalan untuk {}.", profile.business_name));
            Ok(0)
        }
        Err(Rejection::Conflict { message, .. }) => {
            console.error(message);
            Ok(1)
        }
        Err(_) => {
            console.error("Tempat tidak ditemukan untuk lapak ini.");
            Ok(1)
        }
    }
}
