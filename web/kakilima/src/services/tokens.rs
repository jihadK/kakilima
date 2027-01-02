//! App login tokens (`tbs_personal_access_tokens`): issue (E02), check (the `AppTokens` guard),
//! rotate (E18), revoke one (E03) or all (E17, W07 deactivation, AT-18 number change).
//! Why these are not the framework's personal access tokens: see `crate::domain::access_token`.

use jiff::SignedDuration;
use laravel::db;
use laravel::model::{create, update};
use laravel::time::Timestamp;

use crate::domain::access_token::{Bearer, TokenSecret};
use crate::domain::app::{Scope, TokenPolicy};
use crate::models::{AccessToken, DeviceToken, User};

/// `last_used_at` is written at most once a minute, as the framework does for its tokens.
const LAST_USED_RESOLUTION: SignedDuration = SignedDuration::from_mins(1);

/// A token just issued: the stored row and the plain text shown once.
pub struct Issued {
    pub token: AccessToken,
    pub plain_text: String,
}

impl std::fmt::Debug for Issued {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Issued")
            .field("token", &self.token)
            .finish_non_exhaustive()
    }
}

/// Issues a token for `user_id` with one scope, valid `policy.lifetime_days` (K-12).
pub async fn issue(user_id: u64, scope: Scope, name: &str, policy: TokenPolicy) -> laravel::Result<Issued> {
    let secret = TokenSecret::generate().map_err(|error| laravel::Error::msg(format!("CSPRNG: {error}")))?;
    let token = create!(AccessToken {
        user_id,
        name,
        token_hash: secret.hash(),
        scope: scope.code(),
        expires_at: policy.expires_at(laravel::now().timestamp()),
    })
    .await?;
    let plain_text = secret.plain_text(token.id);

    Ok(Issued { token, plain_text })
}

/// The user and token for a bearer value, or `None` when the token is unknown, wrong, expired,
/// or its account is deactivated or deleted (AT-08).
pub async fn authenticate(bearer: &Bearer) -> laravel::Result<Option<(User, AccessToken)>> {
    let Some(mut token) = AccessToken::query()
        .filter(AccessToken::id.eq(bearer.id))
        .first()
        .await?
    else {
        return Ok(None);
    };
    let now = laravel::now().timestamp();
    if !bearer.matches(&token.token_hash) || now >= token.expires_at || Scope::parse(&token.scope).is_none() {
        return Ok(None);
    }
    let Some(user) = User::query()
        .filter(User::id.eq(token.user_id))
        .filter(User::deleted_at.is_null())
        .filter(User::deactivated_at.is_null())
        .first()
        .await?
    else {
        return Ok(None);
    };

    if token.last_used_at.is_none_or(|used| used + LAST_USED_RESOLUTION <= now) {
        update!(AccessToken::query().filter(AccessToken::id.eq(token.id)) {
            last_used_at: Some(now),
        })
        .await?;
        token.last_used_at = Some(now);
    }

    Ok(Some((user, token)))
}

/// E18: a fresh token (same scope and name, a new 180 days) and the old one revoked, in one
/// transaction. The push token registered with the old token moves to the new one.
pub async fn rotate(current: &AccessToken, policy: TokenPolicy) -> laravel::Result<Option<Issued>> {
    let Some(scope) = Scope::parse(&current.scope) else {
        return Ok(None);
    };
    db::transaction(async |_| {
        let still_there = AccessToken::query()
            .filter(AccessToken::id.eq(current.id))
            .lock_for_update()
            .first()
            .await?;
        if still_there.is_none() {
            return Ok(None);
        }
        let issued = issue(current.user_id, scope, &current.name, policy).await?;
        update!(DeviceToken::query().filter(DeviceToken::access_token_id.eq(current.id)) {
            access_token_id: Some(issued.token.id),
        })
        .await?;
        AccessToken::query()
            .filter(AccessToken::id.eq(current.id))
            .delete()
            .await?;
        Ok(Some(issued))
    })
    .await
}

/// E03: revokes one token; its push token goes with it (FK cascade), and so does a push token
/// the app names in the request.
pub async fn revoke(token: &AccessToken, fcm_token: Option<&str>) -> laravel::Result<()> {
    db::transaction(async |_| {
        if let Some(fcm_token) = fcm_token.map(str::trim).filter(|value| !value.is_empty()) {
            DeviceToken::query()
                .filter(DeviceToken::user_id.eq(token.user_id))
                .filter(DeviceToken::token.eq(fcm_token))
                .delete()
                .await?;
        }
        AccessToken::query()
            .filter(AccessToken::id.eq(token.id))
            .delete()
            .await?;
        Ok(())
    })
    .await
}

/// E17 / AT-08 / AT-18: every token of the account in both apps, and every push token.
pub async fn revoke_all(user_id: u64) -> laravel::Result<u64> {
    db::transaction(async |_| {
        DeviceToken::query()
            .filter(DeviceToken::user_id.eq(user_id))
            .delete()
            .await?;
        AccessToken::query()
            .filter(AccessToken::user_id.eq(user_id))
            .delete()
            .await
    })
    .await
}

/// Deletes tokens that expired more than a day ago (scheduled daily).
pub async fn prune(now: Timestamp) -> laravel::Result<u64> {
    AccessToken::query()
        .filter(AccessToken::expires_at.lt(now - SignedDuration::from_hours(24)))
        .delete()
        .await
}
