//! Sends an OTP code (PLAN-01 §8.2, K-01): WhatsApp first, SMS as fallback, or the dev `log` /
//! test `array` drivers. Every provider attempt leaves a `tbh_message_logs` row without the code.
//!
//! No WhatsApp or SMS provider is contracted yet, so [`provider`] returns [`NotConfigured`] for
//! both: on a server the code cannot be sent and E01 answers 503 `OTP_GAGAL_KIRIM`. A real
//! provider implements [`OtpProvider`] and is returned from [`provider`].

use std::sync::Mutex;

use laravel::model::create;

use crate::domain::app::AppId;
use crate::domain::otp::OtpCode;
use crate::domain::otp_delivery::{self, OtpDriver};
use crate::domain::phone::Phone;
use crate::models::{MessageChannel, MessageLog};

/// What to send, for whom.
pub struct OtpMessage<'a> {
    pub phone: &'a Phone,
    pub code: &'a OtpCode,
    pub app: AppId,
    pub user_id: Option<u64>,
    /// SMS Retriever hash of `app`, if configured.
    pub sms_app_hash: Option<&'a str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preference {
    /// WhatsApp, then SMS when WhatsApp fails (K-01).
    WhatsappFirst,
    /// The "Kirim lewat SMS" button.
    SmsOnly,
}

/// Both channels failed (503 `OTP_GAGAL_KIRIM`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the OTP could not be delivered on any channel")]
pub struct NotDelivered;

/// Why a provider refused a message. Never contains the code.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct ProviderError(pub String);

/// A WhatsApp or SMS provider.
pub trait OtpProvider: Send + Sync {
    /// Short name stored in `tbh_message_logs.provider`.
    fn name(&self) -> &'static str;

    /// Sends `text` to `phone`; returns the provider's message id when it gives one.
    fn send(&self, phone: &Phone, text: &str) -> impl Future<Output = Result<Option<String>, ProviderError>> + Send;
}

/// The stand-in until a provider is contracted: every send fails, nothing leaves the server.
pub struct NotConfigured;

impl OtpProvider for NotConfigured {
    fn name(&self) -> &'static str {
        "belum-dikonfigurasi"
    }

    async fn send(&self, _phone: &Phone, _text: &str) -> Result<Option<String>, ProviderError> {
        Err(ProviderError("penyedia belum dikonfigurasi".to_owned()))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Channel {
    Whatsapp,
    Sms,
}

fn provider(_channel: Channel) -> NotConfigured {
    NotConfigured
}

/// Sends the code with `driver`; returns the channel that succeeded.
pub async fn deliver(
    driver: OtpDriver,
    message: &OtpMessage<'_>,
    preference: Preference,
) -> laravel::Result<Result<MessageChannel, NotDelivered>> {
    match driver {
        OtpDriver::Log => {
            // Only reachable with APP_ENV=local (start-up check in src/app.rs). Masked number.
            tracing::info!(
                target: "kakilima::otp",
                phone = %otp_delivery::mask_phone(message.phone),
                app = message.app.code(),
                "Kode OTP (APP_ENV=local): {}",
                message.code.expose()
            );
            log_attempt(message, MessageChannel::Log, "log", Ok(None)).await?;
            Ok(Ok(MessageChannel::Log))
        }
        OtpDriver::Array => {
            outbox::push(message.phone, message.code.expose(), message.app);
            Ok(Ok(MessageChannel::Log))
        }
        OtpDriver::Whatsapp | OtpDriver::Sms => {
            let channels: &[Channel] = if driver == OtpDriver::Sms || preference == Preference::SmsOnly {
                &[Channel::Sms]
            } else {
                &[Channel::Whatsapp, Channel::Sms]
            };
            for &channel in channels {
                let sender = provider(channel);
                let (text, stored) = match channel {
                    Channel::Whatsapp => (
                        otp_delivery::whatsapp_text(message.code.expose()),
                        MessageChannel::Whatsapp,
                    ),
                    Channel::Sms => (
                        otp_delivery::sms_text(message.code.expose(), message.sms_app_hash),
                        MessageChannel::Sms,
                    ),
                };
                let result = sender.send(message.phone, &text).await;
                let sent = result.is_ok();
                if let Err(error) = &result {
                    tracing::warn!(
                        target: "kakilima::otp",
                        phone = %otp_delivery::mask_phone(message.phone),
                        provider = sender.name(),
                        %error,
                        "OTP gagal dikirim"
                    );
                }
                log_attempt(message, stored, sender.name(), result).await?;
                if sent {
                    return Ok(Ok(stored));
                }
            }
            Ok(Err(NotDelivered))
        }
    }
}

async fn log_attempt(
    message: &OtpMessage<'_>,
    channel: MessageChannel,
    provider: &str,
    result: Result<Option<String>, ProviderError>,
) -> laravel::Result<()> {
    let (status, provider_message_id, error) = match result {
        Ok(id) => ("DIKIRIM", id, None),
        Err(error) => ("GAGAL", None, Some(error.0.chars().take(255).collect::<String>())),
    };
    create!(MessageLog {
        phone: message.phone.as_str(),
        user_id: message.user_id,
        purpose: "OTP",
        channel,
        provider,
        provider_message_id,
        status,
        error,
    })
    .await?;
    Ok(())
}

/// Codes "sent" by the `array` driver, for feature tests (the driver only starts under
/// `APP_ENV=testing`). Tests read the latest code for the number they used.
pub mod outbox {
    use super::*;

    static SENT: Mutex<Vec<(String, String, AppId)>> = Mutex::new(Vec::new());

    pub(super) fn push(phone: &Phone, code: &str, app: AppId) {
        SENT.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push((
            phone.as_str().to_owned(),
            code.to_owned(),
            app,
        ));
    }

    /// The last code sent to `phone` (E.164), if any.
    pub fn latest(phone: &str) -> Option<String> {
        SENT.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .rev()
            .find(|(to, ..)| to == phone)
            .map(|(_, code, _)| code.clone())
    }

    /// How many codes were sent to `phone`.
    pub fn count(phone: &str) -> usize {
        SENT.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .filter(|(to, ..)| to == phone)
            .count()
    }
}
