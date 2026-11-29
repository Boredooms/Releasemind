//! Envelope encryption for provider credentials stored in `integrations` (docs/07-integrations/integration-secret-management.md).
//!
//! AES-256-GCM, a fresh random 96-bit nonce per encryption, the integration id as associated data (a ciphertext
//! copied onto another row fails to decrypt), and a key version so keys can be rotated. Plaintext tokens exist only
//! in memory for the duration of one provider call and are never logged or returned by any API.

use aes_gcm::aead::{Aead, KeyInit, OsRng, Payload};
use aes_gcm::{AeadCore, Aes256Gcm, Key, Nonce};
use base64::Engine;
use std::fmt;
use uuid::Uuid;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SecretError {
    #[error("ENCRYPTION_KEY must be base64 of exactly 32 bytes")]
    InvalidKey,
    #[error("encryption failed")]
    Encrypt,
    /// Wrong key, wrong key version, wrong row (AAD) or tampered data: indistinguishable on purpose.
    #[error("decryption failed")]
    Decrypt,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sealed {
    pub ciphertext: Vec<u8>,
    pub nonce: Vec<u8>,
    pub key_version: i16,
}

#[derive(Clone)]
pub struct SecretBox {
    cipher: Aes256Gcm,
    version: i16,
}

impl fmt::Debug for SecretBox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SecretBox")
            .field("version", &self.version)
            .field("key", &"<redacted>")
            .finish()
    }
}

impl SecretBox {
    pub fn from_base64(key_b64: &str, version: i16) -> Result<Self, SecretError> {
        let raw = base64::engine::general_purpose::STANDARD
            .decode(key_b64.trim())
            .map_err(|_| SecretError::InvalidKey)?;
        if raw.len() != 32 {
            return Err(SecretError::InvalidKey);
        }
        Ok(Self {
            cipher: Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&raw)),
            version,
        })
    }

    pub fn version(&self) -> i16 {
        self.version
    }

    pub fn seal(&self, integration_id: Uuid, plaintext: &str) -> Result<Sealed, SecretError> {
        let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
        let ciphertext = self
            .cipher
            .encrypt(
                &nonce,
                Payload {
                    msg: plaintext.as_bytes(),
                    aad: integration_id.as_bytes(),
                },
            )
            .map_err(|_| SecretError::Encrypt)?;
        Ok(Sealed {
            ciphertext,
            nonce: nonce.to_vec(),
            key_version: self.version,
        })
    }

    pub fn open(&self, integration_id: Uuid, sealed: &Sealed) -> Result<String, SecretError> {
        if sealed.key_version != self.version || sealed.nonce.len() != 12 {
            return Err(SecretError::Decrypt);
        }
        let bytes = self
            .cipher
            .decrypt(
                Nonce::from_slice(&sealed.nonce),
                Payload {
                    msg: &sealed.ciphertext,
                    aad: integration_id.as_bytes(),
                },
            )
            .map_err(|_| SecretError::Decrypt)?;
        String::from_utf8(bytes).map_err(|_| SecretError::Decrypt)
    }
}

/// Last four characters, for display only. Never the whole token (shorter secrets show nothing).
pub fn display_suffix(token: &str) -> Option<String> {
    let chars: Vec<char> = token.chars().collect();
    (chars.len() >= 12).then(|| chars[chars.len() - 4..].iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "MDEyMzQ1Njc4OWFiY2RlZjAxMjM0NTY3ODlhYmNkZWY=";

    fn sb() -> SecretBox {
        SecretBox::from_base64(KEY, 1).unwrap()
    }

    #[test]
    fn round_trips_and_never_stores_plaintext() {
        let id = Uuid::now_v7();
        let sealed = sb().seal(id, "AbCdEfGh.secret-token-value").unwrap();
        assert!(!String::from_utf8_lossy(&sealed.ciphertext).contains("secret-token-value"));
        assert_eq!(
            sb().open(id, &sealed).unwrap(),
            "AbCdEfGh.secret-token-value"
        );
        assert_eq!((sealed.nonce.len(), sealed.key_version), (12, 1));
    }

    #[test]
    fn a_fresh_nonce_per_encryption() {
        let id = Uuid::now_v7();
        let (a, b) = (
            sb().seal(id, "same").unwrap(),
            sb().seal(id, "same").unwrap(),
        );
        assert_ne!(a.nonce, b.nonce);
        assert_ne!(a.ciphertext, b.ciphertext);
    }

    #[test]
    fn a_ciphertext_cannot_be_decrypted_with_another_rows_id() {
        let sealed = sb().seal(Uuid::now_v7(), "tok").unwrap();
        assert_eq!(
            sb().open(Uuid::now_v7(), &sealed).unwrap_err(),
            SecretError::Decrypt
        );
    }

    #[test]
    fn tampering_wrong_key_and_wrong_version_fail() {
        let id = Uuid::now_v7();
        let mut sealed = sb().seal(id, "tok").unwrap();
        let ok = sealed.clone();
        sealed.ciphertext[0] ^= 1;
        assert_eq!(sb().open(id, &sealed).unwrap_err(), SecretError::Decrypt);
        let other =
            SecretBox::from_base64("QUJDREVGR0hJSktMTU5PUFFSU1RVVldYWVowMTIzNDU=", 1).unwrap();
        assert_eq!(other.open(id, &ok).unwrap_err(), SecretError::Decrypt);
        assert_eq!(
            SecretBox::from_base64(KEY, 2)
                .unwrap()
                .open(id, &ok)
                .unwrap_err(),
            SecretError::Decrypt
        );
    }

    #[test]
    fn rejects_bad_keys_and_redacts_debug() {
        assert_eq!(
            SecretBox::from_base64("c2hvcnQ=", 1).unwrap_err(),
            SecretError::InvalidKey
        );
        assert_eq!(
            SecretBox::from_base64("not base64!!", 1).unwrap_err(),
            SecretError::InvalidKey
        );
        assert!(!format!("{:?}", sb()).contains(KEY));
    }

    #[test]
    fn display_suffix_never_reveals_short_secrets() {
        assert_eq!(display_suffix("abcdefghijklmnop").as_deref(), Some("mnop"));
        assert_eq!(display_suffix("short"), None);
    }
}
