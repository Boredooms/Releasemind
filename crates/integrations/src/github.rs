//! GitHub App adapter (read side).
//!
//! * App JWT: RS256, `iss` = app id, `iat` = now - 60 s, `exp` = iat + 600 s at most (GitHub allows 10 minutes;
//!   we use `now + 540 s`). Verified live 2026-11-29: `GET /app` accepts it.
//! * Installation tokens come from `POST /app/installations/{id}/access_tokens`, are cached in memory for at most
//!   50 minutes (GitHub issues 60), refreshed early when they are about to expire, and are never persisted:
//!   the type has no `Serialize` and a redacting `Debug`.
//! * Every request sends `Accept: application/vnd.github+json` and `X-GitHub-Api-Version: 2022-11-28`.
//!
//! The repository (`owner/name`) always comes from configuration: a project's `repository_full_name`.
use base64::Engine;

use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use reqwest::{header, Method, StatusCode};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fmt;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const API_VERSION: &str = "2022-11-28";
/// Installation tokens are valid for 60 minutes; never keep one longer than 50.
const MAX_CACHE: Duration = Duration::from_secs(50 * 60);
/// Refresh slightly early so a token never expires mid-request.
const REFRESH_MARGIN: Duration = Duration::from_secs(60);

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum GithubError {
    #[error("github rejected the app credentials")]
    Unauthorized,
    #[error("github resource not found or not accessible to the installation")]
    NotFound,
    #[error("github rate limited the request")]
    RateLimited { retry_after: Option<Duration> },
    #[error("github unavailable (status {0})")]
    Unavailable(u16),
    #[error("github request timed out")]
    Timeout,
    #[error("github transport error")]
    Transport,
    #[error("github response invalid: {0}")]
    InvalidResponse(String),
    #[error("GITHUB_PRIVATE_KEY is not a valid RSA private key")]
    InvalidKey,
}

impl GithubError {
    pub fn class(&self) -> &'static str {
        match self {
            Self::Unauthorized => "unauthorized",
            Self::NotFound => "not_found",
            Self::RateLimited { .. } => "rate_limited",
            Self::Unavailable(_) => "unavailable",
            Self::Timeout => "timeout",
            Self::Transport => "unreachable",
            Self::InvalidResponse(_) => "invalid_response",
            Self::InvalidKey => "invalid_key",
        }
    }
}

#[derive(Clone)]
pub struct GithubConfig {
    pub app_id: String,
    /// PEM, with real newlines (literal `\n` sequences are accepted and converted).
    pub private_key_pem: String,
    pub api_url: String,
    pub timeout: Duration,
}

impl fmt::Debug for GithubConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GithubConfig")
            .field("app_id", &self.app_id)
            .field("api_url", &self.api_url)
            .field("private_key", &"<redacted>")
            .finish()
    }
}

/// A short-lived installation token. Deliberately not `Serialize`/`Clone`-to-storage; `Debug` is redacted.
pub struct InstallationToken(String);

impl InstallationToken {
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for InstallationToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InstallationToken(<redacted>)")
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Installation {
    pub id: i64,
    pub account: String,
    pub repository_selection: String,
    pub permissions: Value,
    pub events: Vec<String>,
}

pub struct GithubApp {
    cfg: GithubConfig,
    http: reqwest::Client,
    key: EncodingKey,
    /// installation id -> (token, fetched at, expires at as reported by GitHub, in unix seconds)
    cache: Mutex<HashMap<i64, (String, Instant, i64)>>,
}

impl fmt::Debug for GithubApp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GithubApp").field("cfg", &self.cfg).finish()
    }
}

fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

impl GithubApp {
    pub fn new(cfg: GithubConfig) -> Result<Self, GithubError> {
        let pem = cfg.private_key_pem.replace("\\n", "\n");
        let key = EncodingKey::from_rsa_pem(pem.as_bytes()).map_err(|_| GithubError::InvalidKey)?;
        let http = reqwest::Client::builder()
            .timeout(cfg.timeout)
            .user_agent(concat!("ReleaseMind/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|_| GithubError::Transport)?;
        Ok(Self {
            cfg,
            http,
            key,
            cache: Mutex::new(HashMap::new()),
        })
    }

    /// RS256 JWT identifying the app. `iat` is backdated 60 s for clock skew; lifetime 600 s from `iat` at most.
    pub fn app_jwt_at(&self, now: i64) -> Result<String, GithubError> {
        let claims = json!({ "iat": now - 60, "exp": now + 540, "iss": self.cfg.app_id });
        encode(&Header::new(Algorithm::RS256), &claims, &self.key)
            .map_err(|_| GithubError::InvalidKey)
    }

    async fn call(
        &self,
        method: Method,
        path: &str,
        bearer: &str,
        body: Option<&Value>,
    ) -> Result<(StatusCode, Value), GithubError> {
        let mut req = self
            .http
            .request(
                method,
                format!("{}{}", self.cfg.api_url.trim_end_matches('/'), path),
            )
            .bearer_auth(bearer)
            .header(header::ACCEPT, "application/vnd.github+json")
            .header("X-GitHub-Api-Version", API_VERSION);
        if let Some(b) = body {
            req = req.json(b);
        }
        let resp = req.send().await.map_err(|e| {
            if e.is_timeout() {
                GithubError::Timeout
            } else {
                GithubError::Transport
            }
        })?;
        let status = resp.status();
        let retry_after = resp
            .headers()
            .get(header::RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.trim().parse::<u64>().ok())
            .map(Duration::from_secs);
        let limited = status == StatusCode::TOO_MANY_REQUESTS
            || (status == StatusCode::FORBIDDEN
                && resp
                    .headers()
                    .get("x-ratelimit-remaining")
                    .and_then(|v| v.to_str().ok())
                    == Some("0"));
        let text = resp.text().await.map_err(|_| GithubError::Transport)?;
        match status {
            s if s.is_success() => Ok((
                s,
                if text.is_empty() {
                    Value::Null
                } else {
                    serde_json::from_str(&text)
                        .map_err(|e| GithubError::InvalidResponse(format!("not json: {e}")))?
                },
            )),
            _ if limited => Err(GithubError::RateLimited { retry_after }),
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(GithubError::Unauthorized),
            StatusCode::NOT_FOUND => Err(GithubError::NotFound),
            s if s.is_server_error() => Err(GithubError::Unavailable(s.as_u16())),
            s => Err(GithubError::InvalidResponse(format!(
                "unexpected status {}",
                s.as_u16()
            ))),
        }
    }

    async fn as_app(&self, path: &str) -> Result<Value, GithubError> {
        let jwt = self.app_jwt_at(now_unix())?;
        Ok(self.call(Method::GET, path, &jwt, None).await?.1)
    }

    /// `GET /app`: proves the app id and key are valid.
    pub async fn app_info(&self) -> Result<Value, GithubError> {
        self.as_app("/app").await
    }

    /// The installation covering `owner/repo`, or `None` when the app is not installed there.
    pub async fn repo_installation(
        &self,
        owner: &str,
        repo: &str,
    ) -> Result<Option<Installation>, GithubError> {
        match self
            .as_app(&format!("/repos/{owner}/{repo}/installation"))
            .await
        {
            Ok(v) => Ok(Some(Installation {
                id: v["id"]
                    .as_i64()
                    .ok_or_else(|| GithubError::InvalidResponse("installation has no id".into()))?,
                account: v["account"]["login"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string(),
                repository_selection: v["repository_selection"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string(),
                permissions: v["permissions"].clone(),
                events: v["events"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|e| e.as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default(),
            })),
            Err(GithubError::NotFound) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Recent webhook deliveries as GitHub recorded them (App JWT). Used to confirm real deliveries reached the ingress.
    pub async fn hook_deliveries(&self, per_page: u8) -> Result<Vec<Value>, GithubError> {
        let v = self
            .as_app(&format!("/app/hook/deliveries?per_page={per_page}"))
            .await?;
        Ok(v.as_array().cloned().unwrap_or_default())
    }

    /// Installations of this app (`GET /app/installations`, app JWT).
    pub async fn installations(&self) -> Result<Vec<Value>, GithubError> {
        let v = self.as_app("/app/installations?per_page=100").await?;
        Ok(v.as_array().cloned().unwrap_or_default())
    }
    /// Repositories an installation can access (`GET /installation/repositories`, installation token).
    pub async fn installation_repositories(
        &self,
        t: &InstallationToken,
    ) -> Result<Vec<Value>, GithubError> {
        let v = self
            .get(t, "/installation/repositories?per_page=100")
            .await?;
        Ok(v["repositories"].as_array().cloned().unwrap_or_default())
    }
    /// A token for the installation; cached for at most 50 minutes and refreshed before GitHub's own expiry.
    pub async fn installation_token(
        &self,
        installation_id: i64,
    ) -> Result<InstallationToken, GithubError> {
        {
            let cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
            if let Some((tok, fetched, expires)) = cache.get(&installation_id) {
                if fetched.elapsed() < MAX_CACHE
                    && *expires - now_unix() > REFRESH_MARGIN.as_secs() as i64
                {
                    return Ok(InstallationToken(tok.clone()));
                }
            }
        }
        let jwt = self.app_jwt_at(now_unix())?;
        let (_, v) = self
            .call(
                Method::POST,
                &format!("/app/installations/{installation_id}/access_tokens"),
                &jwt,
                Some(&json!({})),
            )
            .await?;
        let token = v["token"]
            .as_str()
            .ok_or_else(|| GithubError::InvalidResponse("access token missing".into()))?
            .to_string();
        let expires = v["expires_at"]
            .as_str()
            .and_then(chrono_parse)
            .unwrap_or_else(|| now_unix() + 3600);
        self.cache
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(installation_id, (token.clone(), Instant::now(), expires));
        Ok(InstallationToken(token))
    }

    async fn get(&self, token: &InstallationToken, path: &str) -> Result<Value, GithubError> {
        Ok(self.call(Method::GET, path, token.expose(), None).await?.1)
    }

    pub async fn list_pulls(
        &self,
        t: &InstallationToken,
        owner: &str,
        repo: &str,
        per_page: u8,
    ) -> Result<Vec<Value>, GithubError> {
        let v = self.get(t, &format!("/repos/{owner}/{repo}/pulls?state=all&sort=updated&direction=desc&per_page={per_page}")).await?;
        Ok(v.as_array().cloned().unwrap_or_default())
    }

    pub async fn pull(
        &self,
        t: &InstallationToken,
        owner: &str,
        repo: &str,
        number: i64,
    ) -> Result<Value, GithubError> {
        self.get(t, &format!("/repos/{owner}/{repo}/pulls/{number}"))
            .await
    }

    /// Up to 500 changed paths (the schema cap).
    pub async fn pull_files(
        &self,
        t: &InstallationToken,
        owner: &str,
        repo: &str,
        number: i64,
    ) -> Result<Vec<String>, GithubError> {
        let mut out = vec![];
        for page in 1..=5 {
            let v = self
                .get(
                    t,
                    &format!("/repos/{owner}/{repo}/pulls/{number}/files?per_page=100&page={page}"),
                )
                .await?;
            let arr = v.as_array().cloned().unwrap_or_default();
            let n = arr.len();
            out.extend(
                arr.iter()
                    .filter_map(|f| f["filename"].as_str().map(String::from)),
            );
            if n < 100 {
                break;
            }
        }
        out.truncate(500);
        Ok(out)
    }

    pub async fn check_runs(
        &self,
        t: &InstallationToken,
        owner: &str,
        repo: &str,
        sha: &str,
    ) -> Result<Vec<Value>, GithubError> {
        let v = self
            .get(
                t,
                &format!("/repos/{owner}/{repo}/commits/{sha}/check-runs?per_page=50"),
            )
            .await?;
        Ok(v["check_runs"].as_array().cloned().unwrap_or_default())
    }

    pub async fn workflow_runs(
        &self,
        t: &InstallationToken,
        owner: &str,
        repo: &str,
        sha: &str,
    ) -> Result<Vec<Value>, GithubError> {
        let v = self
            .get(
                t,
                &format!("/repos/{owner}/{repo}/actions/runs?head_sha={sha}&per_page=20"),
            )
            .await?;
        Ok(v["workflow_runs"].as_array().cloned().unwrap_or_default())
    }
}

/// RFC3339 `...Z` to unix seconds without pulling chrono into this crate.
fn chrono_parse(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() < 20 || b[4] != b'-' || b[10] != b'T' {
        return None;
    }
    let n = |r: std::ops::Range<usize>| s.get(r)?.parse::<i64>().ok();
    let (y, mo, d, h, mi, se) = (
        n(0..4)?,
        n(5..7)?,
        n(8..10)?,
        n(11..13)?,
        n(14..16)?,
        n(17..19)?,
    );
    // days from civil (Howard Hinnant)
    let y2 = if mo <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doy = (153 * ((mo + 9) % 12) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(days * 86_400 + h * 3600 + mi * 60 + se)
}

/// Reduces a repository's check runs to one verdict for `release_changes.ci_status`.
pub fn ci_status_from(check_runs: &[Value], workflow_runs: &[Value]) -> &'static str {
    let mut conclusions: Vec<(&str, Option<&str>)> = check_runs
        .iter()
        .map(|c| (c["status"].as_str().unwrap_or(""), c["conclusion"].as_str()))
        .collect();
    conclusions.extend(
        workflow_runs
            .iter()
            .map(|w| (w["status"].as_str().unwrap_or(""), w["conclusion"].as_str())),
    );
    if conclusions.is_empty() {
        return "unknown";
    }
    if conclusions.iter().any(|(_, c)| {
        matches!(
            c,
            Some("failure" | "timed_out" | "cancelled" | "action_required" | "startup_failure")
        )
    }) {
        return "failure";
    }
    if conclusions.iter().any(|(s, _)| *s != "completed") {
        return "pending";
    }
    if conclusions
        .iter()
        .all(|(_, c)| matches!(c, Some("success" | "neutral" | "skipped")))
    {
        "success"
    } else {
        "unknown"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_github_timestamps() {
        assert_eq!(chrono_parse("2026-11-29T10:00:00Z"), Some(1_795_946_400));
        assert_eq!(chrono_parse("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(chrono_parse("nonsense"), None);
    }

    #[test]
    fn ci_status_rollup() {
        let ok = json!({ "status": "completed", "conclusion": "success" });
        let bad = json!({ "status": "completed", "conclusion": "failure" });
        let running = json!({ "status": "in_progress", "conclusion": null });
        assert_eq!(ci_status_from(&[], &[]), "unknown");
        assert_eq!(
            ci_status_from(std::slice::from_ref(&ok), std::slice::from_ref(&ok)),
            "success"
        );
        assert_eq!(ci_status_from(&[ok.clone(), bad], &[]), "failure");
        assert_eq!(ci_status_from(&[ok, running], &[]), "pending");
    }
}

/// A repository-relative file path that is safe to splice into a contents URL.
pub fn is_safe_repo_path(p: &str) -> bool {
    !p.is_empty()
        && p.len() <= 300
        && !p.starts_with('/')
        && !p.split('/').any(|s| s.is_empty() || s == "." || s == "..")
        && p.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'/'))
}

/// The repository a write targets.
#[derive(Debug, Clone, Copy)]
pub struct Repo<'a> {
    pub owner: &'a str,
    pub name: &'a str,
}

/// A file read from a repository, decoded.
#[derive(Debug, Clone)]
pub struct RepoFile {
    pub path: String,
    pub sha: String,
    pub content: String,
}

impl GithubApp {
    /// `GET /repos/{o}/{r}` → default branch name.
    pub async fn default_branch(
        &self,
        t: &InstallationToken,
        owner: &str,
        repo: &str,
    ) -> Result<String, GithubError> {
        let v = self.get(t, &format!("/repos/{owner}/{repo}")).await?;
        v["default_branch"]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| GithubError::InvalidResponse("no default_branch".into()))
    }
    /// Text-sized blobs on a branch (`GET /repos/{o}/{r}/git/trees/{branch}?recursive=1`).
    pub async fn tree(
        &self,
        t: &InstallationToken,
        owner: &str,
        repo: &str,
        branch: &str,
    ) -> Result<Vec<(String, u64)>, GithubError> {
        let v = self
            .get(
                t,
                &format!("/repos/{owner}/{repo}/git/trees/{branch}?recursive=1"),
            )
            .await?;
        Ok(v["tree"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|e| e["type"] == "blob")
            .filter_map(|e| {
                Some((
                    e["path"].as_str()?.to_string(),
                    e["size"].as_u64().unwrap_or(0),
                ))
            })
            .collect())
    }
    /// `GET /repos/{o}/{r}/contents/{path}?ref=` decoded from base64. Non-UTF-8 files are refused.
    pub async fn file(
        &self,
        t: &InstallationToken,
        owner: &str,
        repo: &str,
        path: &str,
        branch: &str,
    ) -> Result<RepoFile, GithubError> {
        if !is_safe_repo_path(path) {
            return Err(GithubError::InvalidResponse("unsafe path".into()));
        }
        let v = self
            .get(
                t,
                &format!("/repos/{owner}/{repo}/contents/{path}?ref={branch}"),
            )
            .await?;
        let raw: String = v["content"]
            .as_str()
            .unwrap_or_default()
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(raw)
            .map_err(|_| GithubError::InvalidResponse("content is not base64".into()))?;
        let content = String::from_utf8(bytes)
            .map_err(|_| GithubError::InvalidResponse("not a text file".into()))?;
        Ok(RepoFile {
            path: path.to_string(),
            sha: v["sha"].as_str().unwrap_or_default().to_string(),
            content,
        })
    }
    /// Creates `refs/heads/{branch}` at the tip of `base`.
    pub async fn create_branch(
        &self,
        t: &InstallationToken,
        owner: &str,
        repo: &str,
        base: &str,
        branch: &str,
    ) -> Result<(), GithubError> {
        let r = self
            .get(t, &format!("/repos/{owner}/{repo}/git/ref/heads/{base}"))
            .await?;
        let sha = r["object"]["sha"]
            .as_str()
            .ok_or_else(|| GithubError::InvalidResponse("no base sha".into()))?
            .to_string();
        self.call(
            Method::POST,
            &format!("/repos/{owner}/{repo}/git/refs"),
            t.expose(),
            Some(&serde_json::json!({ "ref": format!("refs/heads/{branch}"), "sha": sha })),
        )
        .await?;
        Ok(())
    }
    /// Commits one file on `branch` (`PUT /repos/{o}/{r}/contents/{path}`); `sha` is the blob being replaced.
    pub async fn commit_file(
        &self,
        t: &InstallationToken,
        r: Repo<'_>,
        f: &RepoFile,
        content: &str,
        branch: &str,
        message: &str,
    ) -> Result<String, GithubError> {
        if !is_safe_repo_path(&f.path) {
            return Err(GithubError::InvalidResponse("unsafe path".into()));
        }
        let (owner, repo) = (r.owner, r.name);
        let body = serde_json::json!({ "message": message, "content": base64::engine::general_purpose::STANDARD.encode(content), "branch": branch, "sha": f.sha });
        let (_, v) = self
            .call(
                Method::PUT,
                &format!("/repos/{owner}/{repo}/contents/{}", f.path),
                t.expose(),
                Some(&body),
            )
            .await?;
        Ok(v["commit"]["sha"].as_str().unwrap_or_default().to_string())
    }
    /// Opens a pull request (`POST /repos/{o}/{r}/pulls`).
    pub async fn open_pull(
        &self,
        t: &InstallationToken,
        r: Repo<'_>,
        title: &str,
        head: &str,
        base: &str,
        body: &str,
    ) -> Result<Value, GithubError> {
        let (owner, repo) = (r.owner, r.name);
        let (_, v) = self.call(Method::POST, &format!("/repos/{owner}/{repo}/pulls"), t.expose(), Some(&serde_json::json!({ "title": title, "head": head, "base": base, "body": body }))).await?;
        Ok(v)
    }
}
