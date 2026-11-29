//! Clerk session-JWT verification with a JWKS cache (docs/05-api/api-authentication.md).
//!
//! UNVERIFIED: Clerk's session-token claim set and JWKS path follow Clerk's public docs
//! (https://clerk.com/docs/guides/sessions/manual-jwt-verification); live verification against the
//! development instance is recorded in docs/15-implementation/open-questions.md. Verified: 2026-11-29.

use jsonwebtoken::jwk::{Jwk, JwkSet};
use jsonwebtoken::{decode, decode_header, errors::ErrorKind, Algorithm, DecodingKey, Validation};
use serde::Deserialize;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

pub const JWKS_TTL: Duration = Duration::from_secs(12 * 3600);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AuthError {
    #[error("auth.missing_token")]
    MissingToken,
    #[error("auth.invalid_token")]
    InvalidToken,
    #[error("auth.token_expired")]
    TokenExpired,
    #[error("auth.invalid_issuer")]
    InvalidIssuer,
    #[error("auth.invalid_authorized_party")]
    InvalidAuthorizedParty,
    #[error("auth.jwks_unavailable")]
    JwksUnavailable,
}

impl AuthError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::MissingToken => "auth.missing_token",
            Self::InvalidToken => "auth.invalid_token",
            Self::TokenExpired => "auth.token_expired",
            Self::InvalidIssuer => "auth.invalid_issuer",
            Self::InvalidAuthorizedParty => "auth.invalid_authorized_party",
            Self::JwksUnavailable => "auth.jwks_unavailable",
        }
    }
    pub fn http_status(&self) -> u16 {
        if matches!(self, Self::JwksUnavailable) {
            503
        } else {
            401
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub iss: String,
    pub exp: u64,
    #[serde(default)]
    pub azp: Option<String>,
    #[serde(default)]
    pub sid: Option<String>,
    #[serde(default)]
    pub org_id: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
}

enum JwksSource {
    Remote {
        url: String,
        client: reqwest::Client,
    },
    Static,
}

pub struct ClerkVerifier {
    issuer: String,
    allowed_azp: Vec<String>,
    source: JwksSource,
    cache: RwLock<Option<(Instant, JwkSet)>>,
}

impl ClerkVerifier {
    pub fn new(issuer: String, jwks_url: String, allowed_azp: Vec<String>) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .expect("http client");
        Self {
            issuer,
            allowed_azp,
            source: JwksSource::Remote {
                url: jwks_url,
                client,
            },
            cache: RwLock::new(None),
        }
    }

    /// Fixed key set; used by tests and offline tooling.
    pub fn with_static_jwks(issuer: String, allowed_azp: Vec<String>, jwks: JwkSet) -> Self {
        Self {
            issuer,
            allowed_azp,
            source: JwksSource::Static,
            cache: RwLock::new(Some((Instant::now(), jwks))),
        }
    }

    async fn fetch(&self) -> Result<JwkSet, AuthError> {
        match &self.source {
            JwksSource::Static => Err(AuthError::InvalidToken),
            JwksSource::Remote { url, client } => {
                let resp = client.get(url).send().await.map_err(|e| {
                    tracing::warn!(error = %e.without_url(), "jwks fetch failed");
                    AuthError::JwksUnavailable
                })?;
                if !resp.status().is_success() {
                    tracing::warn!(status = %resp.status(), "jwks fetch returned non-success");
                    return Err(AuthError::JwksUnavailable);
                }
                resp.json::<JwkSet>()
                    .await
                    .map_err(|_| AuthError::JwksUnavailable)
            }
        }
    }

    async fn key_for(&self, kid: &str) -> Result<Jwk, AuthError> {
        {
            let guard = self.cache.read().await;
            if let Some((at, set)) = guard.as_ref() {
                if at.elapsed() < JWKS_TTL {
                    if let Some(j) = set.find(kid) {
                        return Ok(j.clone());
                    }
                }
            }
        }
        // Unknown kid or expired cache: refresh once.
        let fresh = self.fetch().await?;
        let found = fresh.find(kid).cloned();
        *self.cache.write().await = Some((Instant::now(), fresh));
        found.ok_or(AuthError::InvalidToken)
    }

    pub async fn verify(&self, token: &str) -> Result<Claims, AuthError> {
        let header = decode_header(token).map_err(|_| AuthError::InvalidToken)?;
        // Only RS256 is accepted: rejects `none`, HS* key-confusion and other algorithms.
        if header.alg != Algorithm::RS256 {
            return Err(AuthError::InvalidToken);
        }
        let kid = header.kid.ok_or(AuthError::InvalidToken)?;
        let jwk = self.key_for(&kid).await?;
        let key = DecodingKey::from_jwk(&jwk).map_err(|_| AuthError::InvalidToken)?;
        let mut v = Validation::new(Algorithm::RS256);
        v.leeway = 30;
        v.validate_nbf = true;
        v.validate_aud = false;
        v.set_issuer(&[self.issuer.as_str()]);
        v.set_required_spec_claims(&["exp", "iss", "sub"]);
        let data = decode::<Claims>(token, &key, &v).map_err(|e| match e.kind() {
            ErrorKind::ExpiredSignature => AuthError::TokenExpired,
            ErrorKind::InvalidIssuer => AuthError::InvalidIssuer,
            _ => AuthError::InvalidToken,
        })?;
        let c = data.claims;
        if c.sub.trim().is_empty() {
            return Err(AuthError::InvalidToken);
        }
        if let (Some(azp), false) = (&c.azp, self.allowed_azp.is_empty()) {
            if !self.allowed_azp.iter().any(|a| a == azp) {
                return Err(AuthError::InvalidAuthorizedParty);
            }
        }
        Ok(c)
    }
}

pub fn bearer(header_value: Option<&str>) -> Result<&str, AuthError> {
    let v = header_value.ok_or(AuthError::MissingToken)?;
    let token = v
        .strip_prefix("Bearer ")
        .or_else(|| v.strip_prefix("bearer "))
        .ok_or(AuthError::InvalidToken)?;
    if token.trim().is_empty() {
        return Err(AuthError::MissingToken);
    }
    Ok(token.trim())
}

#[cfg(test)]
mod tests {
    use super::*;
    use jsonwebtoken::{encode, EncodingKey, Header};
    use serde_json::json;

    const ISS: &str = "https://example.clerk.accounts.dev";
    const KEY: &[u8] = include_bytes!("../tests/fixtures/test_key.pem");
    const OTHER: &[u8] = include_bytes!("../tests/fixtures/other_key.pem");
    const JWK: &str = include_str!("../tests/fixtures/test_key.jwk.json");

    fn now() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }

    fn verifier() -> ClerkVerifier {
        let jwk: Jwk = serde_json::from_str(JWK).unwrap();
        ClerkVerifier::with_static_jwks(
            ISS.into(),
            vec!["http://localhost:5173".into()],
            JwkSet { keys: vec![jwk] },
        )
    }

    fn sign(claims: serde_json::Value, pem: &[u8], kid: &str) -> String {
        let mut h = Header::new(Algorithm::RS256);
        h.kid = Some(kid.into());
        encode(&h, &claims, &EncodingKey::from_rsa_pem(pem).unwrap()).unwrap()
    }

    fn good() -> serde_json::Value {
        json!({ "sub": "user_123", "iss": ISS, "exp": now() + 600, "nbf": now() - 5, "azp": "http://localhost:5173", "sid": "sess_1" })
    }

    #[tokio::test]
    async fn accepts_valid_token() {
        let c = verifier()
            .verify(&sign(good(), KEY, "kid_test_key"))
            .await
            .unwrap();
        assert_eq!(c.sub, "user_123");
        assert_eq!(c.sid.as_deref(), Some("sess_1"));
    }

    #[tokio::test]
    async fn rejects_expired_beyond_leeway() {
        let mut c = good();
        c["exp"] = json!(now() - 120);
        assert_eq!(
            verifier()
                .verify(&sign(c, KEY, "kid_test_key"))
                .await
                .unwrap_err(),
            AuthError::TokenExpired
        );
    }

    #[tokio::test]
    async fn accepts_expired_within_30s_leeway() {
        let mut c = good();
        c["exp"] = json!(now() - 10);
        assert!(verifier()
            .verify(&sign(c, KEY, "kid_test_key"))
            .await
            .is_ok());
    }

    #[tokio::test]
    async fn rejects_wrong_issuer() {
        let mut c = good();
        c["iss"] = json!("https://evil.example");
        assert_eq!(
            verifier()
                .verify(&sign(c, KEY, "kid_test_key"))
                .await
                .unwrap_err(),
            AuthError::InvalidIssuer
        );
    }

    #[tokio::test]
    async fn rejects_wrong_signature_and_unknown_kid() {
        // signed by a different key but claiming the trusted kid
        let t = sign(good(), OTHER, "kid_test_key");
        assert_eq!(
            verifier().verify(&t).await.unwrap_err(),
            AuthError::InvalidToken
        );
        // unknown kid, static source cannot refresh
        let t = sign(good(), KEY, "kid_unknown");
        assert_eq!(
            verifier().verify(&t).await.unwrap_err(),
            AuthError::InvalidToken
        );
    }

    #[tokio::test]
    async fn rejects_alg_none_and_hs256_confusion() {
        use base64_url::enc;
        let header = enc(r#"{"alg":"none","typ":"JWT","kid":"kid_test_key"}"#);
        let body = enc(&good().to_string());
        let unsigned = format!("{header}.{body}.");
        assert_eq!(
            verifier().verify(&unsigned).await.unwrap_err(),
            AuthError::InvalidToken
        );

        let mut h = Header::new(Algorithm::HS256);
        h.kid = Some("kid_test_key".into());
        let hs = encode(&h, &good(), &EncodingKey::from_secret(JWK.as_bytes())).unwrap();
        assert_eq!(
            verifier().verify(&hs).await.unwrap_err(),
            AuthError::InvalidToken
        );
    }

    #[tokio::test]
    async fn rejects_untrusted_authorized_party_and_missing_sub() {
        let mut c = good();
        c["azp"] = json!("https://attacker.example");
        assert_eq!(
            verifier()
                .verify(&sign(c, KEY, "kid_test_key"))
                .await
                .unwrap_err(),
            AuthError::InvalidAuthorizedParty
        );
        let mut c = good();
        c.as_object_mut().unwrap().remove("sub");
        assert_eq!(
            verifier()
                .verify(&sign(c, KEY, "kid_test_key"))
                .await
                .unwrap_err(),
            AuthError::InvalidToken
        );
    }

    #[test]
    fn bearer_parsing() {
        assert_eq!(bearer(None), Err(AuthError::MissingToken));
        assert_eq!(bearer(Some("Basic abc")), Err(AuthError::InvalidToken));
        assert_eq!(bearer(Some("Bearer abc")), Ok("abc"));
    }

    mod base64_url {
        pub fn enc(s: &str) -> String {
            // minimal base64url without padding for test fixtures
            const T: &[u8; 64] =
                b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
            let b = s.as_bytes();
            let mut out = String::new();
            for chunk in b.chunks(3) {
                let n = (chunk[0] as u32) << 16
                    | (*chunk.get(1).unwrap_or(&0) as u32) << 8
                    | *chunk.get(2).unwrap_or(&0) as u32;
                for i in 0..=chunk.len() {
                    out.push(T[((n >> (18 - 6 * i)) & 63) as usize] as char);
                }
            }
            out
        }
    }
}
