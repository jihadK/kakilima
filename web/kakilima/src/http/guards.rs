//! `AppTokens`: the request guard for the two mobile apps (AT-01). Reads `Authorization: Bearer`,
//! checks the token in `tbs_personal_access_tokens` (`crate::services::tokens`), and hands the
//! framework its scope, so `RequireScopes` enforces `pembeli` / `pedagang` (403).
//!
//! A missing, malformed, unknown, expired, or revoked token — or a token whose account has been
//! deactivated (AT-08) — is 401 with a `WWW-Authenticate: Bearer` challenge, like the framework's
//! own tokens.

use laravel::auth::{RequestGuard, Scopes};
use laravel::container::singleton;
use laravel::prelude::*;

use crate::domain::access_token::Bearer;
use crate::models::{AccessToken, User};
use crate::services::tokens;

#[singleton]
pub struct AppTokens;

/// The token that authenticated the request.
#[derive(Debug, Clone)]
pub struct CurrentToken(pub AccessToken);

impl RequestGuard for AppTokens {
    type User = User;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<User>> {
        let Some(value) = request.bearer_token().map(str::to_owned) else {
            return Err(challenge("Bearer"));
        };
        let Some(bearer) = Bearer::parse(value.trim()) else {
            return Err(challenge(INVALID));
        };
        let Some((user, token)) = tokens::authenticate(&bearer).await? else {
            return Err(challenge(INVALID));
        };

        request
            .extensions_mut()
            .insert([token.scope.clone()].into_iter().collect::<Scopes>());
        request.extensions_mut().insert(CurrentToken(token));
        Ok(Some(user))
    }
}

const INVALID: &str = r#"Bearer error="invalid_token""#;

fn challenge(value: &str) -> laravel::Error {
    laravel::abort(401).with_header("WWW-Authenticate", value)
}

/// The current token of a request that passed `Authenticate::via::<AppTokens>()`.
pub fn current_token(request: &Request) -> laravel::Result<AccessToken> {
    request
        .extension::<CurrentToken>()
        .map(|current| current.0.clone())
        .ok_or_else(|| laravel::abort(401))
}
