//! W14 Tempat & jadwal: list, add, edit (spot + whole schedule in one save), soft delete
//! (PLAN-02 AT2-10..16, KPT-139, KPT-142).

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::config::lapak::Lapak;
use crate::http::handlers::admin::sellers::{find_profile, lapak_header};
use crate::http::handlers::admin::support;
use crate::models::Admin;
use crate::services::lapak;
use crate::services::spots::{self, Actor, Saved, ScheduleInput, SpotFields};

pub const NOT_FOUND_MESSAGE: &str = "Tempat ini sudah dihapus. Daftar dimuat ulang.";

pub async fn index(Params(id): Params<u64>) -> laravel::Result<Page> {
    let profile = find_profile(id).await?;
    let seller = lapak_header(&profile).await?;
    let spots = spots::list(profile.id).await?;
    let removal_suggestion = if spots.len() >= Lapak::current().max_spots as usize {
        spots::removal_suggestion(&spots)
    } else {
        None
    };
    let primary_successor_id = spots::primary_successor(&spots);
    let mangkal_radius_m = spots::mangkal_radius_m().await?;
    let notification = lapak::notify_state(profile.user_id).await?;

    Ok(inertia::render(
        "Admin/Sellers/Spots",
        props! {
            seller,
            spots,
            limits => json!({ "max_spots": Lapak::current().max_spots }),
            removal_suggestion,
            primary_successor_id,
            mangkal_radius_m,
            notification,
        },
    ))
}

#[laravel::input]
pub struct ScheduleRow {
    #[serde(default)]
    days: Vec<u8>,
    start: Option<String>,
    end: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SpotForm {
    name: Option<String>,
    address: Option<String>,
    landmark: Option<String>,
    lat: Option<f64>,
    lng: Option<f64>,
    area_code: Option<String>,
    custom_area_name: Option<String>,
    #[serde(default)]
    is_primary: bool,
    #[serde(default)]
    #[validate(max_items(50))]
    schedules: Vec<ScheduleRow>,
    photo: Option<UploadedFile>,
    #[serde(default)]
    remove_photo: bool,
    updated_at: Option<String>,
}

async fn fields(form: &SpotForm) -> laravel::Result<SpotFields> {
    let photo = match &form.photo {
        Some(file) => Some(support::upload(file).await?),
        None => None,
    };
    Ok(SpotFields {
        name: form.name.clone(),
        address: form.address.clone(),
        landmark: form.landmark.clone(),
        lat: form.lat,
        lng: form.lng,
        area_code: form.area_code.clone(),
        custom_area_name: form.custom_area_name.clone(),
        is_primary: form.is_primary,
        schedules: form
            .schedules
            .iter()
            .map(|row| ScheduleInput {
                days: row.days.clone(),
                start: row.start.clone().unwrap_or_default(),
                end: row.end.clone().unwrap_or_default(),
            })
            .collect(),
        photo,
        remove_photo: form.remove_photo,
    })
}

fn saved(profile_id: u64, saved: &Saved) -> laravel::Result<Redirect> {
    support::toast(format!("{} disimpan.", saved.spot.name))?;
    inertia::flash(
        "spot_saved",
        json!({
            "id": saved.spot.id,
            "warnings": saved.warnings,
            "near_spot_id": saved.near_spot_id,
        }),
    )?;
    Ok(Redirect::to(format!("/admin/sellers/{profile_id}/spots")))
}

pub async fn store(
    Authenticated(admin): Authenticated<Admin>,
    Params(id): Params<u64>,
    form: ValidRequest<SpotForm>,
) -> laravel::Result<Redirect> {
    let profile = find_profile(id).await?;
    let ip = support::ip(form.request());
    let fields = fields(&form).await?;
    let actor = Actor {
        admin_id: admin.id,
        ip: Some(&ip),
    };
    match spots::create(&profile, &fields, actor).await? {
        Ok(spot) => saved(profile.id, &spot),
        Err(rejection) => support::reject(rejection, NOT_FOUND_MESSAGE),
    }
}

pub async fn update(
    Authenticated(admin): Authenticated<Admin>,
    Params((id, spot_id)): Params<(u64, u64)>,
    form: ValidRequest<SpotForm>,
) -> laravel::Result<Redirect> {
    let profile = find_profile(id).await?;
    let ip = support::ip(form.request());
    let fields = fields(&form).await?;
    let actor = Actor {
        admin_id: admin.id,
        ip: Some(&ip),
    };
    let expected = support::version(form.updated_at.as_deref());
    match spots::update(&profile, spot_id, &fields, expected, actor).await? {
        Ok(spot) => saved(profile.id, &spot),
        Err(rejection) => support::reject(rejection, NOT_FOUND_MESSAGE),
    }
}

pub async fn destroy(
    Authenticated(admin): Authenticated<Admin>,
    Params((id, spot_id)): Params<(u64, u64)>,
    request: Request,
) -> laravel::Result<Redirect> {
    let profile = find_profile(id).await?;
    let ip = support::ip(&request);
    let actor = Actor {
        admin_id: admin.id,
        ip: Some(&ip),
    };
    match spots::delete(&profile, spot_id, actor).await? {
        Ok(deleted) => {
            support::toast(match &deleted.new_primary {
                Some(next) => format!("{} dihapus. {next} menjadi tempat utama.", deleted.name),
                None => format!("{} dihapus.", deleted.name),
            })?;
            Ok(Redirect::to(format!("/admin/sellers/{}/spots", profile.id)))
        }
        Err(rejection) => support::reject(rejection, NOT_FOUND_MESSAGE),
    }
}
