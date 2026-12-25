//! `account.ron` in a game folder, which the game and the launcher both write: the account the
//! player is signed in to, and what the game needs from the hub to join servers with it.

use ed25519_dalek::SigningKey;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::{AccountSummary, CertificateResponse};
use crate::identity::{key_from_hex, key_to_hex, CERTIFICATE_LIFETIME_SECS};

/// The account of the player on a hub. It holds secrets (the session token and the seed of the
/// device key), so it is written readable by its owner only.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct AccountFile {
    /// The base URL of the hub the account is on.
    pub hub: String,
    pub username: String,
    pub account: Uuid,
    /// The bearer token of the session.
    pub session: String,
    /// The seed of the Ed25519 device key, hex. Made once with the file: it never leaves this
    /// computer, only its public half goes to the hub.
    pub device_key: String,
    /// The last certificate and its signature, base64, as the hub sent them.
    #[serde(default)]
    pub certificate: Option<String>,
    #[serde(default)]
    pub signature: Option<String>,
    /// When the certificate expires, in Unix seconds.
    #[serde(default)]
    pub expires_at: Option<u64>,
}

/// Prints everything but the secrets: a `{:?}` of the account must not leak the session or the
/// device key into a log or a failed assertion.
impl std::fmt::Debug for AccountFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AccountFile")
            .field("hub", &self.hub)
            .field("username", &self.username)
            .field("account", &self.account)
            .field("session", &"<redacted>")
            .field("device_key", &"<redacted>")
            .field("certificate", &self.certificate)
            .field("signature", &self.signature)
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

impl AccountFile {
    /// A signed-in account with the device key of `seed`, a new one, and no certificate yet.
    pub fn new(hub: &str, account: &AccountSummary, session: String, seed: &[u8; 32]) -> Self {
        Self {
            hub: hub.to_string(),
            username: account.username.clone(),
            account: account.id,
            session,
            device_key: key_to_hex(seed),
            certificate: None,
            signature: None,
            expires_at: None,
        }
    }

    /// The device key, `None` when the seed of the file is not 32 bytes of hex.
    pub fn signing_key(&self) -> Option<SigningKey> {
        Some(SigningKey::from_bytes(&key_from_hex(&self.device_key)?))
    }

    /// Whether the game should ask the hub for a certificate: it has none, or half of its life
    /// has passed at `now` (Unix seconds).
    pub fn needs_certificate(&self, now: u64) -> bool {
        match (&self.certificate, &self.signature, self.expires_at) {
            (Some(_), Some(_), Some(expires_at)) => {
                now >= expires_at.saturating_sub(CERTIFICATE_LIFETIME_SECS / 2)
            }
            _ => true,
        }
    }

    /// Keeps the certificate the hub sent; `false`, and nothing changed, when it is not well
    /// formed.
    pub fn set_certificate(&mut self, response: &CertificateResponse) -> bool {
        if response.signed_certificate().is_none() {
            return false;
        }
        self.certificate = Some(response.certificate.clone());
        self.signature = Some(response.signature.clone());
        self.expires_at = Some(response.expires_at);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn uncertified() -> AccountFile {
        let account = AccountSummary {
            id: Uuid::from_u128(0x0102030405060708_090a0b0c0d0e0f10),
            username: "Alex".into(),
        };
        AccountFile::new("https://hub.test", &account, "token".into(), &[7; 32])
    }

    fn certified(expires_at: u64) -> AccountFile {
        AccountFile {
            certificate: Some("AQID".into()),
            signature: Some("AQID".into()),
            expires_at: Some(expires_at),
            ..uncertified()
        }
    }

    #[test]
    fn a_certificate_is_renewed_at_half_of_its_life() {
        let week = CERTIFICATE_LIFETIME_SECS;
        let expires_at = 10 * week;
        let file = certified(expires_at);
        let half = expires_at - week / 2;

        assert!(!file.needs_certificate(expires_at - week));
        assert!(!file.needs_certificate(half - 1));
        assert!(file.needs_certificate(half));
        assert!(file.needs_certificate(expires_at + 1));
    }

    #[test]
    fn a_missing_or_partial_certificate_is_renewed_at_once() {
        let mut file = certified(u64::MAX);
        assert!(!file.needs_certificate(0));
        file.signature = None;
        assert!(file.needs_certificate(0));
        file.certificate = None;
        file.expires_at = None;
        assert!(file.needs_certificate(0));
    }

    #[test]
    fn a_certificate_that_is_not_base64_is_not_kept() {
        let mut file = uncertified();
        let bad = CertificateResponse {
            certificate: "!!".into(),
            signature: "AQID".into(),
            expires_at: 5,
        };
        assert!(!file.set_certificate(&bad));
        assert_eq!(file.certificate, None);
        let good = CertificateResponse {
            certificate: "AQID".into(),
            signature: "A".repeat(86) + "==",
            expires_at: 5,
        };
        assert!(file.set_certificate(&good));
        assert_eq!(file.expires_at, Some(5));
    }
}
