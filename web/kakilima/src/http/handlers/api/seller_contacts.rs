//! `POST /api/v1/sellers/{id}/contact` — E33 `revealSellerContact` (PLAN-03 AT3-15, KP3-10).
//! Token scope `pembeli` only; the number is never cached (`no-store`).

use laravel::prelude::*;
use serde_json::json;

use crate::domain::phone::Phone;
use crate::http::api_errors::coded;
use crate::services::browse::{self, Contact};
use crate::services::sellers;

pub async fn store(Params(id): Params<i64>) -> laravel::Result<Response> {
    let response = match browse::contact(id).await? {
        Contact::NotListed => coded(404, "TIDAK_DITEMUKAN", "Lapak tidak ditemukan."),
        Contact::Hidden => coded(
            403,
            "KONTAK_TIDAK_TERSEDIA",
            "Pedagang ini tidak menampilkan nomor teleponnya.",
        ),
        Contact::Shown { business_name, phone } => {
            let Ok(number) = Phone::parse(&phone) else {
                return Ok(coded(
                    403,
                    "KONTAK_TIDAK_TERSEDIA",
                    "Pedagang ini tidak menampilkan nomor teleponnya.",
                ));
            };
            let message = format!("Halo {business_name}, saya lihat lapak Anda di KAKI LIMA.");
            Json(json!({
                "data": {
                    "phone": number.as_str(),
                    "phone_display": number.local_display(),
                    "whatsapp_url": sellers::whatsapp_url(&number, &message),
                }
            }))
            .into_response()
        }
    };

    Ok(response.with_header("cache-control", "no-store"))
}
