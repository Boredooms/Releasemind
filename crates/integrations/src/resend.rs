//! Resend transactional email.
//!
//! Verified against Resend's API reference (Verified: 2026-11-29):
//! * `POST {base}/emails`, `Authorization: Bearer <key>`, JSON `{from, to[], subject, html, text}`, response `{ "id" }`.
//!   An `Idempotency-Key` header (≤ 256 chars, unique per request, kept 24 h) prevents duplicate sends.
//!   <https://resend.com/docs/api-reference/emails/send-email>
//! * `GET {base}/emails/{id}` returns `last_event` (for example `delivered`, `bounced`).
//!   <https://resend.com/docs/api-reference/emails/retrieve-email>
use serde::Deserialize;
use serde_json::json;
use std::fmt;
use std::time::Duration;

#[derive(Debug, thiserror::Error)]
pub enum MailError {
    #[error("resend rejected the credentials")]
    Unauthorized,
    #[error("resend refused the message: {0}")]
    Rejected(String),
    #[error("resend rate limited the request")]
    RateLimited,
    #[error("resend unavailable (status {0})")]
    Unavailable(u16),
    #[error("resend request timed out")]
    Timeout,
    #[error("resend transport error")]
    Transport,
    #[error("resend response invalid: {0}")]
    InvalidResponse(String),
}
impl MailError {
    /// Worth retrying through the outbox backoff.
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            Self::RateLimited | Self::Unavailable(_) | Self::Timeout | Self::Transport
        )
    }
    pub fn class(&self) -> &'static str {
        match self {
            Self::Unauthorized => "invalid_credentials",
            Self::Rejected(_) => "rejected",
            Self::RateLimited => "rate_limited",
            Self::Unavailable(_) => "unavailable",
            Self::Timeout => "timeout",
            Self::Transport => "transport",
            Self::InvalidResponse(_) => "invalid_response",
        }
    }
}

#[derive(Clone)]
pub struct ResendConfig {
    pub api_url: String,
    pub api_key: String,
    pub from: String,
    pub timeout: Duration,
}
impl fmt::Debug for ResendConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ResendConfig")
            .field("api_url", &self.api_url)
            .field("from", &self.from)
            .field("api_key", &"[redacted]")
            .finish()
    }
}

pub struct Email<'a> {
    pub to: &'a str,
    pub subject: &'a str,
    pub html: &'a str,
    pub text: &'a str,
    pub idempotency_key: &'a str,
}

#[derive(Debug, Clone)]
pub struct ResendClient {
    cfg: ResendConfig,
    http: reqwest::Client,
}

#[derive(Deserialize)]
struct Sent {
    id: String,
}
#[derive(Deserialize)]
struct Retrieved {
    last_event: Option<String>,
}

impl ResendClient {
    pub fn new(cfg: ResendConfig) -> Result<Self, MailError> {
        let http = reqwest::Client::builder()
            .timeout(cfg.timeout)
            .build()
            .map_err(|_| MailError::Transport)?;
        Ok(Self { cfg, http })
    }
    pub fn from_address(&self) -> &str {
        &self.cfg.from
    }
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.cfg.api_url.trim_end_matches('/'), path)
    }
    async fn check(resp: reqwest::Response) -> Result<reqwest::Response, MailError> {
        let s = resp.status();
        if s.is_success() {
            return Ok(resp);
        }
        let body = resp.text().await.unwrap_or_default();
        let msg = serde_json::from_str::<serde_json::Value>(&body)
            .ok()
            .and_then(|v| v["message"].as_str().map(str::to_string))
            .unwrap_or_else(|| format!("status {}", s.as_u16()));
        Err(match s.as_u16() {
            401 | 403 => MailError::Unauthorized,
            429 => MailError::RateLimited,
            400 | 404 | 409 | 422 => MailError::Rejected(msg.chars().take(200).collect()),
            c if c >= 500 => MailError::Unavailable(c),
            c => MailError::Unavailable(c),
        })
    }
    fn map_send(e: reqwest::Error) -> MailError {
        if e.is_timeout() {
            MailError::Timeout
        } else {
            MailError::Transport
        }
    }
    /// Sends one message; returns Resend's email id. The same idempotency key never sends twice within 24 h.
    pub async fn send(&self, m: &Email<'_>) -> Result<String, MailError> {
        let resp = self
            .http
            .post(self.url("/emails"))
            .bearer_auth(&self.cfg.api_key)
            .header("Idempotency-Key", m.idempotency_key.chars().take(256).collect::<String>())
            .json(&json!({ "from": self.cfg.from, "to": [m.to], "subject": m.subject, "html": m.html, "text": m.text }))
            .send()
            .await
            .map_err(Self::map_send)?;
        let resp = Self::check(resp).await?;
        let s: Sent = resp
            .json()
            .await
            .map_err(|e| MailError::InvalidResponse(e.to_string()))?;
        if s.id.is_empty() {
            return Err(MailError::InvalidResponse("empty id".into()));
        }
        Ok(s.id)
    }
    /// The latest delivery event Resend recorded for a sent email (`None` when it reports none yet).
    pub async fn last_event(&self, id: &str) -> Result<Option<String>, MailError> {
        if !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err(MailError::InvalidResponse("bad id".into()));
        }
        let resp = self
            .http
            .get(self.url(&format!("/emails/{id}")))
            .bearer_auth(&self.cfg.api_key)
            .send()
            .await
            .map_err(Self::map_send)?;
        let resp = Self::check(resp).await?;
        let r: Retrieved = resp
            .json()
            .await
            .map_err(|e| MailError::InvalidResponse(e.to_string()))?;
        Ok(r.last_event)
    }
}

/// `j•••@example.com`: enough for a person to recognise their own address, not enough to harvest it.
pub fn mask_email(email: &str) -> String {
    match email.split_once('@') {
        Some((local, domain)) if !local.is_empty() => {
            let first: String = local.chars().take(1).collect();
            format!("{first}•••@{domain}")
        }
        _ => "•••".into(),
    }
}

/// Minimal address check before anything is stored or sent (`local@domain.tld`, no spaces, ≤ 254 chars).
pub fn is_plausible_email(s: &str) -> bool {
    let s = s.trim();
    if s.len() > 254 || s.chars().any(char::is_whitespace) {
        return false;
    }
    match s.split_once('@') {
        Some((l, d)) => {
            !l.is_empty()
                && d.contains('.')
                && !d.starts_with('.')
                && !d.ends_with('.')
                && !d.contains('@')
        }
        None => false,
    }
}
