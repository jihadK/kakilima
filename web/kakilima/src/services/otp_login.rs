//! E01 request a code and E02 verify it and sign in (PLAN-01 §4.2, §5.4, AT-02..AT-04, AT-08,
//! AT-18, K-01, K-03). `crate::domain::otp` decides; this module loads and stores.
//!
//! - A row in `tbs_otp_codes` exists only for a code the provider accepted (D-12), so its
//!   `created_at` values are the sends counted by the cooldown and the hourly / daily limits.
//! - Wrong codes per number (the `OTP_MAKS_SALAH_PER_JAM` lock) are kept in the cache as a list of
//!   times (`tbs_cache` in production; PLAN-01 §5.4 allows the cache table).
//! - Test numbers (`OTP_TEST_NUMBERS`, `APP_ENV=local` only) get their fixed code, skip the
//!   per-number send limits, and are never sent anywhere.

use jiff::{SignedDuration, Timestamp};
use laravel::cache;
use laravel::db;
use laravel::model::{create, update};
use serde_json::json;

use crate::config::api::Api;
use crate::config::otp::Otp;
use crate::domain::access_token;
use crate::domain::app::AppId;
use crate::domain::otp::{self, OtpCode, OtpHasher, OtpPolicy, OtpPurpose, SendRefusal, StoredOtp, VerifyOutcome};
use crate::domain::phone::Phone;
use crate::models::{self, AuditLog, ClientApp, MessageChannel, User};
use crate::services::otp_sender::{self, OtpMessage, Preference};
use crate::services::{settings, tokens};

pub struct CodeRequest<'a> {
    pub phone: &'a str,
    pub app: AppId,
    pub sms_only: bool,
    pub ip: String,
}

#[derive(Debug)]
pub struct CodeSent {
    pub phone: Phone,
    pub channel: MessageChannel,
    pub expires_in: i64,
    pub resend_in: i64,
}

#[derive(Debug)]
pub enum RequestError {
    InvalidPhone,
    Refused(SendRefusal),
    NotDelivered,
}

pub struct CodeCheck<'a> {
    pub phone: &'a str,
    pub code: &'a str,
    pub app: AppId,
    pub device_name: Option<&'a str>,
    pub ip: String,
}

pub struct SignedIn {
    pub user: User,
    pub token: tokens::Issued,
    pub is_new_user: bool,
}

#[derive(Debug)]
pub enum VerifyError {
    InvalidPhone,
    Locked { until: Timestamp },
    Wrong { remaining: u32 },
    Expired,
    Deactivated,
}

async fn policy(api: &Api) -> laravel::Result<OtpPolicy> {
    let all = settings::all().await?;
    settings::current_set(&all)
        .otp_policy(api.otp_maks_salah_per_jam)
        .ok_or_else(|| laravel::Error::msg("otp.* parameters are missing"))
}

fn app_key() -> laravel::Result<String> {
    laravel::config()
        .app
        .key
        .clone()
        .filter(|key| !key.is_empty())
        .ok_or_else(|| laravel::Error::msg("APP_KEY is not set"))
}

fn model_app(app: AppId) -> ClientApp {
    match app {
        AppId::Customer => ClientApp::Customer,
        AppId::Merchant => ClientApp::Merchant,
    }
}

fn domain_app(app: ClientApp) -> AppId {
    match app {
        ClientApp::Customer => AppId::Customer,
        ClientApp::Merchant => AppId::Merchant,
    }
}

fn wrong_key(phone: &Phone) -> String {
    format!("otp-salah:{}", phone.as_str())
}

async fn wrong_attempts(phone: &Phone) -> laravel::Result<Vec<Timestamp>> {
    let seconds: Option<Vec<i64>> = cache::get(&wrong_key(phone)).await?;
    Ok(seconds
        .unwrap_or_default()
        .into_iter()
        .filter_map(|second| Timestamp::from_second(second).ok())
        .collect())
}

async fn record_wrong_attempt(phone: &Phone, now: Timestamp, policy: &OtpPolicy) -> laravel::Result<()> {
    let keep = SignedDuration::from_hours(1) + policy.lock_duration();
    let mut seconds: Vec<i64> = wrong_attempts(phone)
        .await?
        .into_iter()
        .filter(|at| now.duration_since(*at) < keep)
        .map(Timestamp::as_second)
        .collect();
    seconds.push(now.as_second());
    let ttl = std::time::Duration::from_secs(u64::try_from(keep.as_secs()).unwrap_or(3600).max(60));
    cache::put(&wrong_key(phone), seconds, ttl).await?;
    Ok(())
}

/// E01.
pub async fn request_code(
    request: CodeRequest<'_>,
    api: &Api,
    otp_config: &Otp,
) -> laravel::Result<Result<CodeSent, RequestError>> {
    let Ok(phone) = Phone::parse(request.phone) else {
        return Ok(Err(RequestError::InvalidPhone));
    };
    let policy = policy(api).await?;
    let now = laravel::now().timestamp();
    let test_code = otp_config
        .test_numbers(&laravel::config().app.env)
        .code_for(&phone)
        .map(str::to_owned);

    if test_code.is_none() {
        let since = now - SignedDuration::from_hours(24);
        let sends: Vec<Timestamp> = models::OtpCode::query()
            .filter(models::OtpCode::phone.eq(phone.as_str()))
            .filter(models::OtpCode::created_at.ge(since))
            .get()
            .await?
            .into_iter()
            .map(|row| row.created_at)
            .collect();
        let wrong = wrong_attempts(&phone).await?;
        if let Err(refusal) = otp::check_send(&sends, &wrong, now, &policy) {
            return Ok(Err(RequestError::Refused(refusal)));
        }
    }

    let (code, channel) = match test_code {
        Some(fixed) => (fixed_code(&fixed)?, MessageChannel::Log),
        None => {
            let code = OtpCode::generate().map_err(|error| laravel::Error::msg(format!("CSPRNG: {error}")))?;
            let user_id = User::query()
                .filter(User::phone.eq(phone.as_str()))
                .filter(User::deleted_at.is_null())
                .first()
                .await?
                .map(|user| user.id);
            let hash = match request.app {
                AppId::Customer => otp_config.sms_app_hash_customer.as_deref(),
                AppId::Merchant => otp_config.sms_app_hash_merchant.as_deref(),
            };
            let message = OtpMessage {
                phone: &phone,
                code: &code,
                app: request.app,
                user_id,
                sms_app_hash: hash,
            };
            let preference = if request.sms_only {
                Preference::SmsOnly
            } else {
                Preference::WhatsappFirst
            };
            match otp_sender::deliver(otp_config.driver(), &message, preference).await? {
                Ok(channel) => (code, channel),
                Err(_) => return Ok(Err(RequestError::NotDelivered)),
            }
        }
    };

    let key = app_key()?;
    create!(models::OtpCode {
        phone: phone.as_str(),
        purpose: models::OtpPurpose::Login,
        app: model_app(request.app),
        code_hash: OtpHasher::new(key.as_bytes()).hash(&phone, OtpPurpose::Login, request.app, code.expose()),
        channel,
        expires_at: policy.expires_at(now),
        ip_address: request.ip.chars().take(45).collect::<String>(),
    })
    .await?;

    Ok(Ok(CodeSent {
        phone,
        channel,
        expires_in: policy.expires_in_secs(),
        resend_in: policy.resend_in_secs(),
    }))
}

/// A test number's code goes through the same hash as a random one.
fn fixed_code(code: &str) -> laravel::Result<OtpCode> {
    OtpCode::fixed(code).ok_or_else(|| laravel::Error::msg("OTP_TEST_NUMBERS code is not 6 digits"))
}

enum Checked {
    Wrong(u32),
    Expired,
    Deactivated,
    SignedIn(Box<SignedIn>),
}

/// E02.
pub async fn verify_code(check: CodeCheck<'_>, api: &Api) -> laravel::Result<Result<SignedIn, VerifyError>> {
    let Ok(phone) = Phone::parse(check.phone) else {
        return Ok(Err(VerifyError::InvalidPhone));
    };
    let policy = policy(api).await?;
    let now = laravel::now().timestamp();
    if let Some(until) = otp::lock_until(&wrong_attempts(&phone).await?, now, &policy) {
        return Ok(Err(VerifyError::Locked { until }));
    }
    let key = app_key()?;
    let token_policy = api.token_policy();

    let checked = db::transaction(async |_| {
        let Some(row) = models::OtpCode::query()
            .filter(models::OtpCode::phone.eq(phone.as_str()))
            .filter(models::OtpCode::purpose.eq(models::OtpPurpose::Login))
            .order_by(models::OtpCode::id.desc())
            .lock_for_update()
            .first()
            .await?
        else {
            return Ok(Checked::Expired);
        };
        let stored = StoredOtp {
            phone: &phone,
            purpose: OtpPurpose::Login,
            app: domain_app(row.app),
            code_hash: row.code_hash.trim(),
            expires_at: row.expires_at,
            attempts: u32::try_from(row.attempts).unwrap_or(u32::MAX),
            consumed_at: row.consumed_at,
        };
        match OtpHasher::new(key.as_bytes()).verify(&stored, check.code.trim(), check.app, now, &policy) {
            VerifyOutcome::Expired => Ok(Checked::Expired),
            VerifyOutcome::Wrong { remaining } => {
                update!(models::OtpCode::query().filter(models::OtpCode::id.eq(row.id)) {
                    attempts: row.attempts.saturating_add(1),
                })
                .await?;
                Ok(Checked::Wrong(remaining))
            }
            VerifyOutcome::Accepted => {
                update!(models::OtpCode::query().filter(models::OtpCode::id.eq(row.id)) {
                    consumed_at: Some(now),
                })
                .await?;
                let (user, is_new_user) = account_for(&phone, now, &check.ip).await?;
                if user.deactivated_at.is_some() {
                    return Ok(Checked::Deactivated);
                }
                let mut user = user;
                update!(user {
                    phone_verified_at: Some(now),
                    last_login_at: Some(now),
                })
                .await?;
                let name = access_token::device_name(check.device_name);
                let token = tokens::issue(user.id, check.app.scope(), &name, token_policy).await?;
                Ok(Checked::SignedIn(Box::new(SignedIn {
                    user,
                    token,
                    is_new_user,
                })))
            }
        }
    })
    .await?;

    Ok(match checked {
        Checked::SignedIn(signed_in) => Ok(*signed_in),
        Checked::Expired => Err(VerifyError::Expired),
        Checked::Deactivated => Err(VerifyError::Deactivated),
        Checked::Wrong(remaining) => {
            record_wrong_attempt(&phone, now, &policy).await?;
            Err(VerifyError::Wrong { remaining })
        }
    })
}

/// The account for a verified number: its own, the one waiting for it as `pending_phone` (AT-18),
/// or a new one (AT-04).
async fn account_for(phone: &Phone, now: Timestamp, ip: &str) -> laravel::Result<(User, bool)> {
    if let Some(user) = User::query()
        .filter(User::phone.eq(phone.as_str()))
        .filter(User::deleted_at.is_null())
        .lock_for_update()
        .first()
        .await?
    {
        return Ok((user, false));
    }

    if let Some(mut user) = User::query()
        .filter(User::pending_phone.eq(phone.as_str()))
        .filter(User::pending_phone_expires_at.gt(now))
        .filter(User::deleted_at.is_null())
        .lock_for_update()
        .first()
        .await?
    {
        let old_phone = user.phone.clone();
        update!(user {
            phone: phone.as_str().to_owned(),
            pending_phone: None,
            pending_phone_expires_at: None,
            pending_phone_set_by_admin_id: None,
        })
        .await?;
        tokens::revoke_all(user.id).await?;
        create!(AuditLog {
            actor_type: "USER",
            actor_id: Some(user.id),
            action: "user.phone_changed",
            subject_type: Some("user".to_owned()),
            subject_id: Some(user.id),
            changes: Some(json!({ "old_phone": old_phone, "new_phone": phone.as_str() })),
            ip_address: Some(ip.chars().take(45).collect::<String>()),
        })
        .await?;
        return Ok((user, false));
    }

    let user = create!(User {
        phone: phone.as_str(),
        phone_verified_at: now,
        last_login_at: now,
    })
    .await?;
    Ok((user, true))
}
