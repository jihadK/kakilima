//! Seller verification transitions V1, V3, V4, V6, V7 done by an Admin (PLAN-01 §4.1).
//!
//! `crate::domain::seller::transition` decides; this module checks the reason against
//! `tbm_reason_options`, then writes the status, the history row, the merchant inbox
//! notification (§8.3) and the audit row in one transaction guarded by the current status.

use laravel::db;
use laravel::model::{create, update};
use serde_json::json;

use crate::domain::seller::{self as rules, Action, Actor, Reason, TransitionCode, TransitionError};
use crate::models::{
    Category, ClientApp, Notification, ReasonOption, SellerProfile, SellerVerificationHistory, SellingStatus,
    VerificationStatus,
};
use crate::services::audit::{self, Subject};

pub fn to_rules(status: VerificationStatus) -> rules::VerificationStatus {
    match status {
        VerificationStatus::MenungguVerifikasi => rules::VerificationStatus::MenungguVerifikasi,
        VerificationStatus::Terverifikasi => rules::VerificationStatus::Terverifikasi,
        VerificationStatus::Ditolak => rules::VerificationStatus::Ditolak,
        VerificationStatus::Nonaktif => rules::VerificationStatus::Nonaktif,
    }
}

pub fn from_rules(status: rules::VerificationStatus) -> VerificationStatus {
    match status {
        rules::VerificationStatus::MenungguVerifikasi => VerificationStatus::MenungguVerifikasi,
        rules::VerificationStatus::Terverifikasi => VerificationStatus::Terverifikasi,
        rules::VerificationStatus::Ditolak => VerificationStatus::Ditolak,
        rules::VerificationStatus::Nonaktif => VerificationStatus::Nonaktif,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ActionError {
    #[error(transparent)]
    Rule(#[from] TransitionError),
    /// The reason code is not an active option of the action's group.
    #[error("unknown reason")]
    UnknownReason,
    /// Another Admin changed the status first (U42).
    #[error("status changed meanwhile")]
    Conflict,
}

impl ActionError {
    /// The message shown to the Admin.
    pub fn message(self) -> &'static str {
        match self {
            Self::Rule(TransitionError::NotAllowed) | Self::Conflict => {
                "Status lapak sudah berubah. Muat ulang halaman lalu coba lagi."
            }
            Self::Rule(TransitionError::WrongActor) => "Anda tidak punya akses untuk aksi ini.",
            Self::Rule(TransitionError::ReasonRequired) | Self::UnknownReason => "Pilih alasan dari daftar.",
            Self::Rule(TransitionError::ReasonNotExpected) => "Aksi ini tidak memakai alasan.",
            Self::Rule(TransitionError::NoteTooLong) => "Catatan maksimal 255 karakter.",
        }
    }
}

/// Active reason options of a group, in display order.
pub async fn reason_options(group: &str) -> laravel::Result<Vec<ReasonOption>> {
    ReasonOption::query()
        .filter(ReasonOption::reason_group.eq(group))
        .filter(ReasonOption::is_active.eq(true))
        .order_by(ReasonOption::sort_order)
        .order_by(ReasonOption::id)
        .get()
        .await
}

/// Label of a reason code within its group (falls back to the code).
pub async fn reason_label(group: &str, code: &str) -> laravel::Result<String> {
    let label = ReasonOption::query()
        .filter(ReasonOption::reason_group.eq(group))
        .filter(ReasonOption::code.eq(code))
        .first()
        .await?
        .map_or_else(|| code.to_owned(), |option| option.label);
    Ok(label)
}

/// Runs Approve / Reject / Deactivate / Reactivate for `profile` on behalf of `admin_id`.
pub async fn apply(
    profile: &SellerProfile,
    action: Action,
    admin_id: u64,
    reason: Option<Reason<'_>>,
    ip: Option<&str>,
) -> laravel::Result<Result<VerificationStatus, ActionError>> {
    let from = profile.verification_status;
    let transition = match rules::transition(Some(to_rules(from)), action, Actor::Admin, reason) {
        Ok(transition) => transition,
        Err(error) => return Ok(Err(error.into())),
    };

    let group = rules::reason_group(action);
    let mut reason_text = None;
    if let (Some(group), Some(reason)) = (group, transition.reason) {
        let known = ReasonOption::query()
            .filter(ReasonOption::reason_group.eq(group))
            .filter(ReasonOption::code.eq(reason.code))
            .filter(ReasonOption::is_active.eq(true))
            .first()
            .await?;
        let Some(option) = known else {
            return Ok(Err(ActionError::UnknownReason));
        };
        reason_text = Some(option.label);
    }

    let to = from_rules(transition.to);
    let now = laravel::now().timestamp();
    let reason_code = transition.reason.map(|reason| reason.code.to_owned());
    let note = transition.reason.and_then(|reason| reason.note).map(str::to_owned);
    let verified_at = if transition.sets_verified_at() {
        Some(now)
    } else {
        profile.verified_at
    };
    let verified_by = if transition.sets_verified_at() {
        Some(admin_id)
    } else {
        profile.verified_by_admin_id
    };
    let selling_status = if transition.forces_offline() {
        SellingStatus::Offline
    } else {
        profile.selling_status
    };
    let notice = notification_text(transition.code, &profile.business_name, reason_text.as_deref());

    let changed = db::transaction(async |_| {
        let rows = update!(SellerProfile::query()
            .filter(SellerProfile::id.eq(profile.id))
            .filter(SellerProfile::verification_status.eq(from))
            .filter(SellerProfile::deleted_at.is_null()) {
            verification_status: to,
            status_reason_code: reason_code.clone(),
            status_note: note.clone(),
            verified_at: verified_at,
            verified_by_admin_id: verified_by,
            selling_status: selling_status,
        })
        .await?;
        if rows == 0 {
            return Ok(false);
        }
        // AT2-36: V6 ends the running session (S4 `ADMIN_NONAKTIF`).
        if transition.forces_offline() {
            crate::services::selling_sessions::close_in_transaction(
                profile.id,
                crate::domain::session::EndReason::AdminNonaktif,
                Some(admin_id),
            )
            .await?;
        }

        create!(SellerVerificationHistory {
            seller_profile_id: profile.id,
            from_status: Some(from),
            to_status: to,
            transition_code: transition.code.code(),
            actor_type: Actor::Admin.code(),
            actor_id: Some(admin_id),
            reason_code: reason_code.clone(),
            note: note.clone(),
        })
        .await?;

        if let (Some(kind), Some((title, body, screen))) = (transition.push_kind(), &notice) {
            create!(Notification {
                user_id: profile.user_id,
                app: ClientApp::Merchant,
                kind,
                title: *title,
                body: body.clone(),
                // OpenAPI `NotificationTarget.id` is `string | null`; these screens need no id.
                target: Some(json!({ "screen": screen, "id": null })),
            })
            .await?;
        }

        audit::admin(
            admin_id,
            action_name(action),
            Some(Subject::new("seller_profile", profile.id)),
            Some(json!({
                "verification_status": [from, to],
                "transition_code": transition.code.code(),
                "reason_code": reason_code,
                "note": note,
            })),
            ip,
        )
        .await?;

        Ok(true)
    })
    .await?;

    Ok(if changed { Ok(to) } else { Err(ActionError::Conflict) })
}

fn action_name(action: Action) -> &'static str {
    match action {
        Action::Approve => "seller.approved",
        Action::Reject => "seller.rejected",
        Action::Deactivate => "seller.deactivated",
        Action::Reactivate => "seller.reactivated",
        Action::RegisterByAdmin => "seller.registered",
        Action::SelfRegister => "seller.self_registered",
        Action::Resubmit => "seller.resubmitted",
    }
}

/// Inbox title, body and target screen for the merchant app (§8.3).
fn notification_text(
    code: TransitionCode,
    business_name: &str,
    reason: Option<&str>,
) -> Option<(&'static str, String, &'static str)> {
    let reason = reason.unwrap_or("Lainnya");
    match code {
        TransitionCode::V3 => Some((
            "Lapak disetujui",
            format!("Selamat! {business_name} sudah disetujui. Tekan Mulai Jualan untuk mulai."),
            "SELLER_HOME",
        )),
        TransitionCode::V4 => Some((
            "Pendaftaran perlu diperbaiki",
            format!("{reason}. Ketuk untuk memperbaiki."),
            "SELLER_REGISTRATION_STATUS",
        )),
        TransitionCode::V6 => Some((
            "Lapak dinonaktifkan",
            format!("Lapak Anda dinonaktifkan Admin: {reason}. Hubungi Admin untuk info."),
            "SELLER_HOME",
        )),
        TransitionCode::V7 => Some((
            "Lapak aktif lagi",
            "Lapak Anda sudah bisa berjualan lagi.".to_owned(),
            "SELLER_HOME",
        )),
        TransitionCode::V1 | TransitionCode::V2 | TransitionCode::V5 => None,
    }
}

/// Active categories for the W04 picker, in display order.
pub async fn active_categories() -> laravel::Result<Vec<Category>> {
    Category::query()
        .filter(Category::is_active.eq(true))
        .filter(Category::deleted_at.is_null())
        .order_by(Category::sort_order)
        .order_by(Category::name)
        .get()
        .await
}

/// W04 input after validation (§6.3).
#[derive(Debug, Clone)]
pub struct NewSeller {
    pub phone: crate::domain::phone::Phone,
    pub owner_name: String,
    pub business_name: String,
    pub category_id: u64,
    pub seller_type: crate::models::SellerType,
    pub stall_photo_path: String,
    pub ktp_photo_path: Option<String>,
    pub spot: Option<NewSpot>,
    pub delivery_enabled: bool,
    pub delivery_fee: laravel::numeric::Decimal,
    pub delivery_radius_km: Option<laravel::numeric::Decimal>,
    pub timezone: crate::models::SellerTimezone,
    pub timezone_source: crate::models::TimezoneSource,
    pub show_contact: bool,
}

#[derive(Debug, Clone)]
pub struct NewSpot {
    pub name: String,
    pub lat: laravel::numeric::Decimal,
    pub lng: laravel::numeric::Decimal,
}

/// What an Admin sees when typing a number in W04 (AT-05).
#[derive(Debug, Clone, serde::Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PhoneOwner {
    New,
    Buyer {
        user_id: u64,
        name: Option<String>,
        deactivated: bool,
    },
    Seller {
        seller_id: u64,
        status: VerificationStatus,
        business_name: String,
    },
}

pub async fn phone_owner(phone: &crate::domain::phone::Phone) -> laravel::Result<PhoneOwner> {
    use crate::models::User;

    let Some(user) = User::query()
        .filter(User::phone.eq(phone.as_str()))
        .filter(User::deleted_at.is_null())
        .first()
        .await?
    else {
        return Ok(PhoneOwner::New);
    };

    let profile = SellerProfile::query()
        .filter(SellerProfile::user_id.eq(user.id))
        .filter(SellerProfile::deleted_at.is_null())
        .first()
        .await?;

    Ok(match profile {
        Some(profile) => PhoneOwner::Seller {
            seller_id: profile.id,
            status: profile.verification_status,
            business_name: profile.business_name,
        },
        None => PhoneOwner::Buyer {
            user_id: user.id,
            name: user.name,
            deactivated: user.deactivated_at.is_some(),
        },
    })
}

/// V1: creates (or links, AT-05) the account and a verified seller profile.
pub async fn register_by_admin(
    input: NewSeller,
    admin_id: u64,
    ip: Option<&str>,
) -> laravel::Result<Result<SellerProfile, PhoneOwner>> {
    use crate::models::{RegistrationChannel, SellerSpot, SpotSource, User};

    let transition = rules::transition(None, Action::RegisterByAdmin, Actor::Admin, None)
        .map_err(|error| laravel::Error::msg(error.to_string()))?;

    let owner = phone_owner(&input.phone).await?;
    let existing_user = match &owner {
        PhoneOwner::Seller { .. } | PhoneOwner::Buyer { deactivated: true, .. } => return Ok(Err(owner)),
        PhoneOwner::Buyer { user_id, .. } => Some(*user_id),
        PhoneOwner::New => None,
    };

    let created = db::transaction(async |_| {
        let user_id = match existing_user {
            Some(user_id) => {
                update!(User::query().filter(User::id.eq(user_id)).filter(User::name.is_null()) {
                    name: Some(input.owner_name.clone()),
                })
                .await?;
                user_id
            }
            None => {
                create!(User {
                    phone: input.phone.as_str(),
                    name: Some(input.owner_name.clone()),
                    created_by_admin_id: Some(admin_id),
                })
                .await?
                .id
            }
        };

        let profile = create!(SellerProfile {
            user_id: user_id,
            business_name: input.business_name.clone(),
            category_id: input.category_id,
            seller_type: input.seller_type,
            stall_photo_path: input.stall_photo_path.clone(),
            ktp_photo_path: input.ktp_photo_path.clone(),
            registration_channel: RegistrationChannel::Admin,
            verification_status: from_rules(transition.to),
            verified_at: Some(laravel::now().timestamp()),
            verified_by_admin_id: Some(admin_id),
            delivery_enabled: input.delivery_enabled,
            delivery_fee: input.delivery_fee,
            delivery_radius_km: input.delivery_radius_km,
            show_contact: input.show_contact,
            timezone: input.timezone,
            timezone_source: input.timezone_source,
            created_by_admin_id: Some(admin_id),
        })
        .await?;

        if let Some(spot) = &input.spot {
            create!(SellerSpot {
                seller_profile_id: profile.id,
                name: spot.name.clone(),
                lat: spot.lat.clone(),
                lng: spot.lng.clone(),
                is_primary: true,
                source: SpotSource::Admin,
                created_by_admin_id: Some(admin_id),
            })
            .await?;
        }

        create!(SellerVerificationHistory {
            seller_profile_id: profile.id,
            to_status: profile.verification_status,
            transition_code: transition.code.code(),
            actor_type: Actor::Admin.code(),
            actor_id: Some(admin_id),
        })
        .await?;

        audit::admin(
            admin_id,
            "seller.registered",
            Some(Subject::new("seller_profile", profile.id)),
            Some(json!({
                "user_id": user_id,
                "linked_existing_account": existing_user.is_some(),
                "transition_code": transition.code.code(),
                "ktp_uploaded": input.ktp_photo_path.is_some(),
            })),
            ip,
        )
        .await?;

        Ok(profile)
    })
    .await;

    match created {
        Ok(profile) => Ok(Ok(profile)),
        // Another Admin registered the same number between the check above and this insert.
        Err(error) if db::is_unique_violation(&error) => match phone_owner(&input.phone).await? {
            owner @ PhoneOwner::Seller { .. } => Ok(Err(owner)),
            _ => Err(error),
        },
        Err(error) => Err(error),
    }
}

/// §8.1 message the Admin sends from their own WhatsApp (no OTP, no password, ≤ 1000 chars).
pub fn whatsapp_message(
    owner_name: &str,
    business_name: &str,
    phone: &crate::domain::phone::Phone,
    play_store_url: &str,
    contact: Option<&str>,
) -> String {
    // BUG-005: while `kontak.wa_admin` is empty the merchant can still reply to this very chat,
    // which the Admin sends from their own WhatsApp.
    let help = contact
        .and_then(|value| crate::domain::phone::Phone::parse(value).ok())
        .map_or_else(
            || "Butuh bantuan? Balas pesan ini.".to_owned(),
            |phone| format!("Butuh bantuan? WhatsApp Admin {}.", phone.local_display()),
        );
    let message = format!(
        "Halo Pak/Bu {owner_name}, lapak *{business_name}* sudah terdaftar di KAKI LIMA.\n\
         1. Pasang aplikasinya: {play_store_url}\n\
         2. Buka aplikasi, ketik nomor HP ini: {phone}\n\
         3. Masukkan kode 6 angka yang dikirim lewat WhatsApp (atau SMS).\n\
         Jangan berikan kode itu kepada siapa pun, termasuk Admin.\n\
         {help}",
        phone = phone.local_display(),
    );
    message.chars().take(1000).collect()
}

/// `https://wa.me/<digits>?text=<message>`.
pub fn whatsapp_url(phone: &crate::domain::phone::Phone, message: &str) -> String {
    let mut encoded = String::with_capacity(message.len() * 3);
    for byte in message.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => encoded.push(char::from(byte)),
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    format!("https://wa.me/{}?text={encoded}", phone.wa_me_digits())
}

/// AT-15: zone of the nearest official area that has coordinates; WIB when unknown.
pub async fn timezone_near(lat: f64, lng: f64) -> laravel::Result<crate::models::SellerTimezone> {
    let zone: Option<String> = db::query!(
        "SELECT timezone FROM tbm_areas
         WHERE lat IS NOT NULL AND lng IS NOT NULL AND is_active
         ORDER BY (lat - {lat}::numeric)^2 + (lng - {lng}::numeric)^2
         LIMIT 1"
    )
    .scalar::<String>()
    .await?;

    Ok(match zone.as_deref() {
        Some("Asia/Makassar") => crate::models::SellerTimezone::Wita,
        Some("Asia/Jayapura") => crate::models::SellerTimezone::Wit,
        _ => crate::models::SellerTimezone::Wib,
    })
}
