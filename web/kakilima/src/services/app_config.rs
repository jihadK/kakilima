//! E10 app configuration: public parameters, version and store links of the calling app, the
//! Admin's WhatsApp number, server time, and the known zones.

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde_json::{Value as Json, json};

use crate::config::api::Api;
use crate::domain::app::AppId;
use crate::domain::phone::Phone;
use crate::domain::timezone::{self, ALL as ZONES};
use crate::models::Setting;
use crate::services::settings;

const WA_ADMIN: &str = "kontak.wa_admin";

/// `store_url_merchant` is `PLAY_STORE_MERCHANT_URL` (shared with the W04/W05 message).
pub async fn for_app(
    app: AppId,
    api: &Api,
    store_url_merchant: &str,
    zone: &TimeZone,
    now: Timestamp,
) -> laravel::Result<Json> {
    let all = settings::all().await?;
    let params = settings::current_set(&all).public_json();

    let store_url = |app: AppId| match app {
        AppId::Customer => api.play_store_customer_url.as_str(),
        AppId::Merchant => store_url_merchant,
    };

    Ok(json!({
        "params": params,
        "app": {
            "min_version": api.minimum_versions()?.of(app).to_string(),
            "latest_version": api.latest_version(app)?.to_string(),
            "play_store_url": store_url(app),
            "other_app_store_url": store_url(app.other()),
            "support_whatsapp": support_whatsapp(&all),
        },
        "server_time": timezone::format_in(now, zone),
        "updated_at": timezone::format_in(public_updated_at(&all).unwrap_or(now), zone),
        "timezones": ZONES.iter().map(|zone| json!({
            "id": zone.iana(),
            "label": zone.label(),
            "offset": zone.offset_label(),
        })).collect::<Vec<_>>(),
    }))
}

/// D-19: `kontak.wa_admin` in E.164, or `null` while it is not filled in.
fn support_whatsapp(all: &[Setting]) -> Option<String> {
    let setting = all.iter().find(|setting| setting.code == WA_ADMIN)?;
    let phone = Phone::parse(setting.value.as_str()?).ok()?;
    Some(phone.as_str().to_owned())
}

/// When a parameter the apps see (including the WhatsApp number) last changed.
fn public_updated_at(all: &[Setting]) -> Option<Timestamp> {
    all.iter()
        .filter(|setting| setting.is_public)
        .map(|setting| setting.updated_at)
        .max()
}
