use super::error::ProviderError;
use super::types::*;
use reqwest::{header, Method, StatusCode};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use std::fmt;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;

/// Self-imposed cap on concurrent management calls per instance.
const MAX_CONCURRENT: usize = 8;

#[derive(Clone)]
pub struct FlagsmithConfig {
    /// e.g. `https://api.flagsmith.com` (no trailing `/api/v1`).
    pub api_url: String,
    /// Organisation API key. Never logged, never returned.
    pub organisation_key: String,
    pub timeout: Duration,
}

impl fmt::Debug for FlagsmithConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FlagsmithConfig")
            .field("api_url", &self.api_url)
            .field("organisation_key", &"<redacted>")
            .field("timeout", &self.timeout)
            .finish()
    }
}

#[derive(Clone)]
pub struct FlagsmithClient {
    http: reqwest::Client,
    base: String,
    key: String,
    permits: Arc<Semaphore>,
}

impl fmt::Debug for FlagsmithClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FlagsmithClient")
            .field("base", &self.base)
            .field("key", &"<redacted>")
            .finish()
    }
}

impl FlagsmithClient {
    pub fn new(cfg: FlagsmithConfig) -> Result<Self, ProviderError> {
        let http = reqwest::Client::builder()
            .timeout(cfg.timeout)
            .user_agent(concat!("ReleaseMind/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|_| ProviderError::Transport)?;
        Ok(Self {
            http,
            base: format!("{}/api/v1", cfg.api_url.trim_end_matches('/')),
            key: cfg.organisation_key,
            permits: Arc::new(Semaphore::new(MAX_CONCURRENT)),
        })
    }

    async fn send(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Value, ProviderError> {
        let _permit = self
            .permits
            .acquire()
            .await
            .map_err(|_| ProviderError::Transport)?;
        let mut req = self
            .http
            .request(method.clone(), format!("{}{}", self.base, path))
            .header(header::AUTHORIZATION, format!("Api-Key {}", self.key))
            .header(header::ACCEPT, "application/json");
        if let Some(b) = body {
            req = req.json(b);
        }
        let started = std::time::Instant::now();
        let resp = req.send().await.map_err(|e| {
            if e.is_timeout() {
                ProviderError::Timeout
            } else {
                ProviderError::Transport
            }
        })?;
        let status = resp.status();
        // Log method, path template and outcome only. Never headers, never bodies.
        tracing::debug!(%method, path, status = status.as_u16(), ms = started.elapsed().as_millis() as u64, "flagsmith call");
        match status {
            s if s.is_success() => {
                let text = resp.text().await.map_err(|_| ProviderError::Transport)?;
                if text.is_empty() {
                    return Ok(Value::Null);
                }
                serde_json::from_str(&text)
                    .map_err(|e| ProviderError::InvalidResponse(format!("body is not json: {e}")))
            }
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(ProviderError::Unauthorized),
            StatusCode::NOT_FOUND => Err(ProviderError::NotFound),
            StatusCode::CONFLICT => Err(ProviderError::Conflict),
            StatusCode::TOO_MANY_REQUESTS => {
                let retry_after = resp
                    .headers()
                    .get(header::RETRY_AFTER)
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.trim().parse::<u64>().ok())
                    .map(Duration::from_secs);
                Err(ProviderError::RateLimited { retry_after })
            }
            s if s.is_server_error() => Err(ProviderError::Unavailable(s.as_u16())),
            s => {
                // Provider error text (never request data or credentials) helps tell a v2-versioning refusal
                // from a validation error.
                let snippet: String = resp
                    .text()
                    .await
                    .unwrap_or_default()
                    .chars()
                    .take(160)
                    .collect();
                Err(ProviderError::InvalidResponse(format!(
                    "unexpected status {}: {snippet}",
                    s.as_u16()
                )))
            }
        }
    }

    /// Crate-internal escape hatch for the provisioning module; the path never leaves this adapter.
    pub(super) async fn raw(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Value, ProviderError> {
        self.send(method, path, body).await
    }

    async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, ProviderError> {
        let v = self.send(Method::GET, path, None).await?;
        serde_json::from_value(v).map_err(|e| ProviderError::InvalidResponse(e.to_string()))
    }

    async fn get_list<T: DeserializeOwned>(&self, path: &str) -> Result<Vec<T>, ProviderError> {
        // Lists are paged objects; follow `next` is unnecessary for the inventories we read (page size
        // is large) but a bare array is also accepted because `/projects/` returns one.
        let v = self.send(Method::GET, path, None).await?;
        if v.is_array() {
            return serde_json::from_value(v)
                .map_err(|e| ProviderError::InvalidResponse(e.to_string()));
        }
        serde_json::from_value::<Page<T>>(v)
            .map(|p| p.results)
            .map_err(|e| ProviderError::InvalidResponse(e.to_string()))
    }

    /// Validates the credential: succeeds only when the token can list projects.
    pub async fn list_projects(&self) -> Result<Vec<Project>, ProviderError> {
        self.get_list("/projects/").await
    }

    pub async fn list_environments(
        &self,
        project_id: i64,
    ) -> Result<Vec<Environment>, ProviderError> {
        self.get_list(&format!("/environments/?project={project_id}"))
            .await
    }

    pub async fn list_features(&self, project_id: i64) -> Result<Vec<Feature>, ProviderError> {
        self.get_list(&format!("/projects/{project_id}/features/"))
            .await
    }

    pub async fn list_feature_states(
        &self,
        environment_id: i64,
        feature_id: i64,
    ) -> Result<Vec<FeatureState>, ProviderError> {
        self.get_list(&format!(
            "/features/featurestates/?environment={environment_id}&feature={feature_id}"
        ))
        .await
    }

    pub async fn list_segments(&self, project_id: i64) -> Result<Vec<SegmentView>, ProviderError> {
        let raw: Vec<RawSegment> = self
            .get_list(&format!("/projects/{project_id}/segments/"))
            .await?;
        Ok(raw.into_iter().map(view).collect())
    }

    pub async fn read_segment(
        &self,
        project_id: i64,
        segment_id: i64,
    ) -> Result<SegmentView, ProviderError> {
        let raw: RawSegment = self
            .get(&format!("/projects/{project_id}/segments/{segment_id}/"))
            .await?;
        Ok(view(raw))
    }

    /// Progressive-delivery write: read, replace only the split value, send the whole rule tree back,
    /// then read again. `Ok` means the provider was observed holding `percentage`.
    pub async fn set_segment_percentage(
        &self,
        project_id: i64,
        segment_id: i64,
        percentage: u8,
    ) -> Result<WriteOutcome, ProviderError> {
        if percentage > 100 {
            return Err(ProviderError::InvalidResponse(
                "percentage out of range".into(),
            ));
        }
        let current = self.read_segment(project_id, segment_id).await?;
        if count_splits(&current.rules) != 1 {
            return Err(ProviderError::InvalidResponse(
                "segment must contain exactly one PERCENTAGE_SPLIT condition".into(),
            ));
        }
        if current.percentage == Some(percentage) {
            return Ok(WriteOutcome {
                desired: percentage,
                observed: percentage,
                no_op: true,
                verified: true,
            });
        }
        let mut rules = current.rules.clone();
        if !set_split_value(&mut rules, percentage) {
            return Err(ProviderError::InvalidResponse(
                "could not locate the split condition".into(),
            ));
        }
        let path = format!("/projects/{project_id}/segments/{segment_id}/");
        self.send(Method::PATCH, &path, Some(&json!({ "rules": rules })))
            .await?;
        // Verification read: the write is not recorded as applied until the provider says so.
        let after = self.read_segment(project_id, segment_id).await?;
        match after.percentage {
            Some(observed) if observed == percentage => Ok(WriteOutcome {
                desired: percentage,
                observed,
                no_op: false,
                verified: true,
            }),
            observed => Err(ProviderError::VerificationMismatch {
                desired: percentage,
                observed,
            }),
        }
    }
}

fn view(raw: RawSegment) -> SegmentView {
    let percentage = if count_splits(&raw.rules) == 1 {
        find_split_value(&raw.rules).and_then(|v| {
            v.as_str()
                .and_then(|s| s.trim().parse::<u8>().ok())
                .or_else(|| v.as_u64().and_then(|n| u8::try_from(n).ok()))
        })
    } else {
        None
    };
    SegmentView {
        id: raw.id,
        name: raw.name,
        project: raw.project,
        rules: raw.rules,
        percentage,
    }
}
