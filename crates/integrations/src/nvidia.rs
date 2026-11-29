//! NVIDIA API Catalog (OpenAI-compatible) chat adapter.
//!
//! Verified live 2026-11-29 against `https://integrate.api.nvidia.com/v1` (https://build.nvidia.com):
//! * `GET /models` with `Authorization: Bearer <key>` lists the catalogue.
//! * `POST /chat/completions` returns `choices[0].message.content` and `usage.{prompt,completion,total}_tokens`.
//! * The catalogue models are reasoning models: a small `max_tokens` is consumed entirely by reasoning and
//!   `content` comes back `null`. The adapter treats that as `EmptyOutput` instead of inventing text.
//!
//! Output is advisory prose only. Nothing in this module can change a release (docs/adr/adr-020).

use reqwest::{header, StatusCode};
use serde::Deserialize;
use serde_json::json;
use std::fmt;
use std::time::{Duration, Instant};

pub const DEFAULT_MODEL: &str = "nvidia/nemotron-3.5-lightning-30b-a3b";

#[derive(Clone)]
pub struct NvidiaConfig {
    pub api_url: String,
    pub api_key: String,
    pub model: String,
    pub timeout: Duration,
}

impl fmt::Debug for NvidiaConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NvidiaConfig")
            .field("api_url", &self.api_url)
            .field("model", &self.model)
            .field("api_key", &"<redacted>")
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Completion {
    pub text: String,
    pub model: String,
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
    pub latency_ms: u64,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum AiError {
    #[error("nvidia rejected the credentials")]
    Unauthorized,
    #[error("nvidia rate limited the request")]
    RateLimited { retry_after: Option<Duration> },
    #[error("nvidia unavailable (status {0})")]
    Unavailable(u16),
    #[error("nvidia request timed out")]
    Timeout,
    #[error("nvidia transport error")]
    Transport,
    #[error("nvidia response invalid: {0}")]
    InvalidResponse(String),
    /// The model produced no visible text (its token budget went to reasoning).
    #[error("model returned no text; raise max_tokens")]
    EmptyOutput,
}

impl AiError {
    pub fn class(&self) -> &'static str {
        match self {
            Self::Unauthorized => "unauthorized",
            Self::RateLimited { .. } => "rate_limited",
            Self::Unavailable(_) => "unavailable",
            Self::Timeout => "timeout",
            Self::Transport => "unreachable",
            Self::InvalidResponse(_) => "invalid_response",
            Self::EmptyOutput => "empty_output",
        }
    }
}

#[derive(Clone)]
pub struct NvidiaClient {
    http: reqwest::Client,
    cfg: NvidiaConfig,
}

impl fmt::Debug for NvidiaClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NvidiaClient")
            .field("cfg", &self.cfg)
            .finish()
    }
}

#[derive(Deserialize)]
struct Resp {
    choices: Vec<Choice>,
    #[serde(default)]
    usage: Option<Usage>,
    #[serde(default)]
    model: Option<String>,
}
#[derive(Deserialize)]
struct Choice {
    message: Msg,
}
#[derive(Deserialize)]
struct Msg {
    #[serde(default)]
    content: Option<String>,
}
#[derive(Deserialize, Default)]
struct Usage {
    #[serde(default)]
    prompt_tokens: u32,
    #[serde(default)]
    completion_tokens: u32,
    #[serde(default)]
    total_tokens: u32,
}

impl NvidiaClient {
    pub fn new(cfg: NvidiaConfig) -> Result<Self, AiError> {
        let http = reqwest::Client::builder()
            .timeout(cfg.timeout)
            .user_agent(concat!("ReleaseMind/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|_| AiError::Transport)?;
        Ok(Self { http, cfg })
    }

    pub fn model(&self) -> &str {
        &self.cfg.model
    }

    /// Lists model ids; also the cheapest way to validate the key.
    pub async fn list_models(&self) -> Result<Vec<String>, AiError> {
        let resp = self
            .http
            .get(format!("{}/models", self.cfg.api_url.trim_end_matches('/')))
            .bearer_auth(&self.cfg.api_key)
            .send()
            .await
            .map_err(map_send)?;
        let status = resp.status();
        check_status(status, &resp)?;
        let v: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| AiError::InvalidResponse(e.to_string()))?;
        Ok(v.get("data")
            .and_then(|d| d.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|m| m.get("id").and_then(|i| i.as_str()).map(String::from))
                    .collect()
            })
            .unwrap_or_default())
    }

    /// One non-streaming chat completion. `max_tokens` must leave room for reasoning (use >= 1024).
    pub async fn complete(
        &self,
        system: &str,
        user: &str,
        max_tokens: u32,
    ) -> Result<Completion, AiError> {
        let started = Instant::now();
        let resp = self
            .http
            .post(format!("{}/chat/completions", self.cfg.api_url.trim_end_matches('/')))
            .bearer_auth(&self.cfg.api_key)
            .header(header::ACCEPT, "application/json")
            .json(&json!({
                "model": self.cfg.model,
                "messages": [{ "role": "system", "content": system }, { "role": "user", "content": user }],
                "max_tokens": max_tokens,
                "temperature": 0.2,
                "stream": false
            }))
            .send()
            .await
            .map_err(map_send)?;
        let status = resp.status();
        check_status(status, &resp)?;
        let body: Resp = resp
            .json()
            .await
            .map_err(|e| AiError::InvalidResponse(e.to_string()))?;
        let text = body
            .choices
            .into_iter()
            .next()
            .and_then(|c| c.message.content)
            .map(|t| t.trim().to_string())
            .unwrap_or_default();
        if text.is_empty() {
            return Err(AiError::EmptyOutput);
        }
        let u = body.usage.unwrap_or_default();
        Ok(Completion {
            text,
            model: body.model.unwrap_or_else(|| self.cfg.model.clone()),
            prompt_tokens: u.prompt_tokens,
            completion_tokens: u.completion_tokens,
            total_tokens: u.total_tokens,
            latency_ms: started.elapsed().as_millis() as u64,
        })
    }
}

fn map_send(e: reqwest::Error) -> AiError {
    if e.is_timeout() {
        AiError::Timeout
    } else {
        AiError::Transport
    }
}

fn check_status(status: StatusCode, resp: &reqwest::Response) -> Result<(), AiError> {
    match status {
        s if s.is_success() => Ok(()),
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(AiError::Unauthorized),
        StatusCode::TOO_MANY_REQUESTS => Err(AiError::RateLimited {
            retry_after: resp
                .headers()
                .get(header::RETRY_AFTER)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.trim().parse::<u64>().ok())
                .map(Duration::from_secs),
        }),
        s if s.is_server_error() => Err(AiError::Unavailable(s.as_u16())),
        s => Err(AiError::InvalidResponse(format!(
            "unexpected status {}",
            s.as_u16()
        ))),
    }
}
