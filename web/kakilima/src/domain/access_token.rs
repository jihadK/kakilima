//! App login tokens (AT-01, AT-19, K-12): the plain-text format, the stored hash, and the check.
//!
//! Why not the framework's own personal access tokens: in Laravel Rust 0.7.0 they belong to the
//! **session guard's user type** (`AuthConfig::tokens`, "personal access tokens belong to the
//! session guard's users"), and an application has exactly one session guard. Ours is the Admin
//! portal (`tbm_admins`), while app tokens belong to `tbm_users`. So app tokens use a request guard
//! (`crate::http::guards::AppTokens`) over `tbs_personal_access_tokens`, built the same way as the
//! framework's: a random secret from the OS CSPRNG, only its SHA-256 stored, looked up by id, and
//! compared in constant time. The guard hands the framework the token's scope (`Scopes`), so the
//! framework's `RequireScopes` middleware enforces `pembeli` / `pedagang`.
//!
//! Plain text: `{id}|{secret}` — the row id, a bar, then [`SECRET_LENGTH`] letters and digits.
//! The plain text is shown once (E02 / E18) and never stored or logged; its `Debug` is redacted.

use std::fmt;

use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

/// Random letters and digits after the bar: 40 base62 characters ≈ 238 bits.
pub const SECRET_LENGTH: usize = 40;

/// Hex length of a stored hash (`tbs_personal_access_tokens.token_hash char(64)`).
pub const HASH_HEX_LENGTH: usize = 64;

/// Longest plain text the guard looks at: a 20-digit id, the bar, and the secret.
const MAX_PLAIN_LENGTH: usize = 20 + 1 + SECRET_LENGTH;

const BASE62: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// The random part of a token. Only [`TokenSecret::hash`] is stored.
#[derive(Clone, PartialEq, Eq)]
pub struct TokenSecret(String);

impl TokenSecret {
    /// A uniformly random secret from the operating system's CSPRNG.
    pub fn generate() -> Result<Self, getrandom::Error> {
        let mut secret = String::with_capacity(SECRET_LENGTH);
        // 62 * 4 = 248: bytes 248..=255 are rejected so every character is equally likely.
        let mut buffer = [0_u8; 64];
        while secret.len() < SECRET_LENGTH {
            getrandom::fill(&mut buffer)?;
            for byte in buffer {
                if byte < 248 && secret.len() < SECRET_LENGTH {
                    secret.push(char::from(BASE62[usize::from(byte % 62)]));
                }
            }
        }
        Ok(Self(secret))
    }

    /// SHA-256 of the secret, 64 lowercase hex characters. The secret has ~238 bits of entropy,
    /// so a plain hash (no key, no stretching) is enough, as in the framework's own tokens.
    pub fn hash(&self) -> String {
        hash_secret(&self.0)
    }

    /// The plain text handed to the app once: `{id}|{secret}`.
    pub fn plain_text(&self, id: u64) -> String {
        format!("{id}|{}", self.0)
    }
}

impl fmt::Debug for TokenSecret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TokenSecret(******)")
    }
}

fn hash_secret(secret: &str) -> String {
    hex::encode(
        Sha256::new()
            .chain_update(b"kakilima-token-v1\0")
            .chain_update(secret.as_bytes())
            .finalize(),
    )
}

/// A bearer value that has the token shape. Anything else is answered 401 without a query.
#[derive(Clone, PartialEq, Eq)]
pub struct Bearer {
    pub id: u64,
    secret: String,
}

impl Bearer {
    pub fn parse(value: &str) -> Option<Self> {
        if value.len() > MAX_PLAIN_LENGTH {
            return None;
        }
        let (id, secret) = value.split_once('|')?;
        if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) || id.starts_with('0') {
            return None;
        }
        if secret.len() != SECRET_LENGTH || !secret.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return None;
        }
        let id = id.parse().ok().filter(|&id| id > 0)?;

        Some(Self {
            id,
            secret: secret.to_owned(),
        })
    }

    /// Constant-time comparison with the stored hash.
    pub fn matches(&self, stored_hash: &str) -> bool {
        hash_secret(&self.secret)
            .as_bytes()
            .ct_eq(stored_hash.trim().as_bytes())
            .into()
    }
}

impl fmt::Debug for Bearer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Bearer").field("id", &self.id).finish_non_exhaustive()
    }
}

/// `device_name` from E02 → `tbs_personal_access_tokens.name` (W07 device list): trimmed, inner
/// whitespace collapsed, at most 60 characters; empty → "HP tanpa nama".
pub fn device_name(input: Option<&str>) -> String {
    let collapsed = input
        .unwrap_or_default()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let name: String = collapsed.chars().filter(|c| !c.is_control()).take(60).collect();
    let name = name.trim().to_owned();
    if name.is_empty() {
        "HP tanpa nama".to_owned()
    } else {
        name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secrets_are_forty_base62_characters_and_vary() {
        let a = TokenSecret::generate().unwrap();
        let b = TokenSecret::generate().unwrap();
        assert_eq!(a.0.len(), SECRET_LENGTH);
        assert!(a.0.bytes().all(|b| b.is_ascii_alphanumeric()));
        assert_ne!(a, b);
    }

    #[test]
    fn plain_text_round_trips_and_matches_only_its_hash() {
        let secret = TokenSecret::generate().unwrap();
        let hash = secret.hash();
        assert_eq!(hash.len(), HASH_HEX_LENGTH);
        let plain = secret.plain_text(15);
        assert!(plain.starts_with("15|"));

        let bearer = Bearer::parse(&plain).unwrap();
        assert_eq!(bearer.id, 15);
        assert!(bearer.matches(&hash));
        assert!(!bearer.matches(&TokenSecret::generate().unwrap().hash()));
        assert!(!bearer.matches(""));
    }

    #[test]
    fn malformed_bearers_are_rejected_before_any_lookup() {
        let secret = "a".repeat(SECRET_LENGTH);
        for value in [
            String::new(),
            secret.clone(),
            format!("|{secret}"),
            format!("0|{secret}"),
            format!("07|{secret}"),
            format!("-1|{secret}"),
            format!("1|{}", &secret[1..]),
            format!("1|{secret}a"),
            format!("1|{}!", &secret[1..]),
            format!("99999999999999999999|{secret}"),
            format!("1 |{secret}"),
        ] {
            assert!(Bearer::parse(&value).is_none(), "{value:?}");
        }
        assert!(Bearer::parse(&format!("1|{secret}")).is_some());
    }

    #[test]
    fn debug_never_shows_the_secret() {
        let secret = TokenSecret::generate().unwrap();
        assert_eq!(format!("{secret:?}"), "TokenSecret(******)");
        let bearer = Bearer::parse(&secret.plain_text(3)).unwrap();
        assert!(!format!("{bearer:?}").contains(&secret.0));
    }

    #[test]
    fn device_names_are_tidied() {
        assert_eq!(device_name(Some("  Redmi   9A ")), "Redmi 9A");
        assert_eq!(device_name(Some("   ")), "HP tanpa nama");
        assert_eq!(device_name(None), "HP tanpa nama");
        assert_eq!(device_name(Some(&"x".repeat(80))).chars().count(), 60);
    }
}
