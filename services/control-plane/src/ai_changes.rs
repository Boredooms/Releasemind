//! AI-assisted code changes (ADR-028). The model proposes a new version of one file; a person reviews the diff
//! and opens the pull request. Nothing is written to the repository until that explicit request, and a pull
//! request is never merged here. The repository always comes from the project.
use crate::error::ApiError;
use crate::extract::{AppState, Tenant};
use crate::github_api::{app, github_error, repository};
use crate::insights::ai_error;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::Json;
use domain::Permission;
use integrations::github::{is_safe_repo_path, Repo};
use integrations::nvidia::AiError;
use persistence::ai::{self, UsageRecord};
use persistence::audit::Actor;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;
use uuid::Uuid;

type S = State<Arc<AppState>>;

/// Files larger than this are not offered: the whole file travels to the model and back.
pub const MAX_FILE_BYTES: u64 = 40_000;
const TEXT_EXT: &[&str] = &[
    "md",
    "txt",
    "rs",
    "ts",
    "tsx",
    "js",
    "jsx",
    "mjs",
    "json",
    "toml",
    "yml",
    "yaml",
    "css",
    "scss",
    "html",
    "py",
    "go",
    "java",
    "kt",
    "rb",
    "sh",
    "sql",
    "graphql",
    "xml",
    "ini",
    "cfg",
    "conf",
    "env.example",
    "dockerfile",
    "makefile",
];

fn is_text_path(p: &str) -> bool {
    let lower = p.to_ascii_lowercase();
    let name = lower.rsplit('/').next().unwrap_or(&lower);
    TEXT_EXT
        .iter()
        .any(|e| name.ends_with(&format!(".{e}")) || name == *e)
        || !name.contains('.')
}

const SYSTEM: &str = "You edit exactly one file in a git repository. Apply the user's instruction to the file. \
Reply with the complete new content of the file and nothing else: no explanation, no markdown code fences, no line numbers. \
Keep everything the instruction does not ask to change exactly as it is, including formatting, comments and the final newline. \
Never add secrets, credentials or network calls the instruction did not ask for.";

/// Models sometimes wrap the file in a fence despite the instruction; unwrap a single outer fence only.
pub fn unfence(s: &str) -> String {
    let t = s.trim_matches('\n');
    if let Some(rest) = t.strip_prefix("```") {
        if let Some(nl) = rest.find('\n') {
            let body = &rest[nl + 1..];
            if let Some(end) = body.rfind("```") {
                return body[..end].to_string();
            }
        }
    }
    s.to_string()
}

#[derive(Deserialize)]
pub struct ProjectQuery {
    pub project_id: Uuid,
}

/// Text files on the default branch that the assistant can edit.
pub async fn files(
    State(s): S,
    t: Tenant,
    Query(q): Query<ProjectQuery>,
) -> Result<Json<Value>, ApiError> {
    t.require(Permission::ProjectRead)?;
    let gh = app(&s)?;
    let (owner, name) = repository(&s, &t, q.project_id).await?;
    let inst = gh
        .repo_installation(&owner, &name)
        .await
        .map_err(|e| github_error(&e))?
        .ok_or_else(not_installed)?;
    let token = gh
        .installation_token(inst.id)
        .await
        .map_err(|e| github_error(&e))?;
    let branch = gh
        .default_branch(&token, &owner, &name)
        .await
        .map_err(|e| github_error(&e))?;
    let mut items: Vec<Value> = gh
        .tree(&token, &owner, &name, &branch)
        .await
        .map_err(|e| github_error(&e))?
        .into_iter()
        .filter(|(p, size)| *size <= MAX_FILE_BYTES && is_safe_repo_path(p) && is_text_path(p))
        .take(500)
        .map(|(p, size)| json!({ "path": p, "size": size }))
        .collect();
    items.sort_by(|a, b| a["path"].as_str().cmp(&b["path"].as_str()));
    Ok(Json(
        json!({ "repository": format!("{owner}/{name}"), "branch": branch, "items": items }),
    ))
}

fn not_installed() -> ApiError {
    ApiError::new(
        StatusCode::CONFLICT,
        "github.not_installed",
        "The ReleaseMind GitHub App is not installed on this repository.",
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditBody {
    pub project_id: Uuid,
    pub path: String,
    pub instruction: String,
}

/// Proposes a new version of one file. Read-only towards GitHub.
pub async fn ai_edit(
    State(s): S,
    t: Tenant,
    Json(b): Json<EditBody>,
) -> Result<Json<Value>, ApiError> {
    t.require(Permission::ReleaseCreate)?;
    let instruction = b.instruction.trim();
    if !(4..=2000).contains(&instruction.chars().count()) {
        return Err(ApiError::validation("instruction", "4 to 2000 characters"));
    }
    if !is_safe_repo_path(&b.path) {
        return Err(ApiError::validation(
            "path",
            "a repository-relative file path",
        ));
    }
    let gh = app(&s)?;
    let (owner, name) = repository(&s, &t, b.project_id).await?;
    let Some(client) = &s.ai else {
        return Err(ApiError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "ai.not_configured",
            "AI changes need NVIDIA_API_KEY to be set.",
        ));
    };
    let inst = gh
        .repo_installation(&owner, &name)
        .await
        .map_err(|e| github_error(&e))?
        .ok_or_else(not_installed)?;
    let token = gh
        .installation_token(inst.id)
        .await
        .map_err(|e| github_error(&e))?;
    let branch = gh
        .default_branch(&token, &owner, &name)
        .await
        .map_err(|e| github_error(&e))?;
    let file = gh
        .file(&token, &owner, &name, &b.path, &branch)
        .await
        .map_err(|e| github_error(&e))?;
    if file.content.len() as u64 > MAX_FILE_BYTES {
        return Err(ApiError::validation(
            "path",
            "file is too large for an AI edit (40 KB)",
        ));
    }
    let user = format!(
        "File: {}\nInstruction: {instruction}\n----- BEGIN FILE -----\n{}\n----- END FILE -----",
        b.path, file.content
    );
    // Reasoning models spend budget before answering: size the budget to the file, retry once larger.
    let budget = ((file.content.len() / 3) as u32 + 2048).min(12_000);
    let attempt = match client.complete(SYSTEM, &user, budget).await {
        Err(AiError::EmptyOutput) => {
            client
                .complete(SYSTEM, &user, (budget * 2).min(16_000))
                .await
        }
        other => other,
    };
    let model = client.model().to_string();
    match attempt {
        Ok(c) => {
            let _ = ai::record_usage(
                &s.pool,
                t.scope,
                UsageRecord {
                    user_id: Some(t.user.id),
                    release_id: None,
                    purpose: "code_change",
                    model: &c.model,
                    prompt_tokens: c.prompt_tokens as i32,
                    completion_tokens: c.completion_tokens as i32,
                    total_tokens: c.total_tokens as i32,
                    latency_ms: c.latency_ms as i32,
                    ok: true,
                    error_class: None,
                },
            )
            .await;
            let mut proposed = unfence(&c.text);
            if file.content.ends_with('\n') && !proposed.ends_with('\n') {
                proposed.push('\n');
            }
            Ok(Json(json!({
                "repository": format!("{owner}/{name}"), "branch": branch, "path": b.path, "base_sha": file.sha,
                "original": file.content, "proposed": proposed, "changed": proposed != file.content,
                "ai_generated": true, "model": c.model,
                "usage": { "prompt_tokens": c.prompt_tokens, "completion_tokens": c.completion_tokens, "total_tokens": c.total_tokens, "latency_ms": c.latency_ms },
            })))
        }
        Err(e) => {
            let _ = ai::record_usage(
                &s.pool,
                t.scope,
                UsageRecord {
                    user_id: Some(t.user.id),
                    release_id: None,
                    purpose: "code_change",
                    model: &model,
                    prompt_tokens: 0,
                    completion_tokens: 0,
                    total_tokens: 0,
                    latency_ms: 0,
                    ok: false,
                    error_class: Some(e.class()),
                },
            )
            .await;
            Err(ai_error(&e))
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PullBody {
    pub project_id: Uuid,
    pub path: String,
    pub base_sha: String,
    pub content: String,
    pub title: String,
    pub instruction: Option<String>,
    pub ai_model: Option<String>,
}

/// Opens a pull request with content the person reviewed. Refuses when the file changed upstream since the
/// proposal (the reviewed diff would no longer be the diff that lands).
pub async fn open_pull_request(
    State(s): S,
    t: Tenant,
    Json(b): Json<PullBody>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    t.require(Permission::ReleaseCreate)?;
    let title = b.title.trim();
    if !(3..=120).contains(&title.chars().count()) {
        return Err(ApiError::validation("title", "3 to 120 characters"));
    }
    if !is_safe_repo_path(&b.path) {
        return Err(ApiError::validation(
            "path",
            "a repository-relative file path",
        ));
    }
    if b.content.len() > 200_000 {
        return Err(ApiError::validation("content", "at most 200 KB"));
    }
    let gh = app(&s)?;
    let (owner, name) = repository(&s, &t, b.project_id).await?;
    let inst = gh
        .repo_installation(&owner, &name)
        .await
        .map_err(|e| github_error(&e))?
        .ok_or_else(not_installed)?;
    let token = gh
        .installation_token(inst.id)
        .await
        .map_err(|e| github_error(&e))?;
    let base = gh
        .default_branch(&token, &owner, &name)
        .await
        .map_err(|e| github_error(&e))?;
    let current = gh
        .file(&token, &owner, &name, &b.path, &base)
        .await
        .map_err(|e| github_error(&e))?;
    if current.sha != b.base_sha {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "github.file_changed",
            "The file changed on the default branch after the proposal. Propose the change again.",
        ));
    }
    if current.content == b.content {
        return Err(ApiError::validation("content", "no change to commit"));
    }
    let branch = format!(
        "releasemind/change-{}",
        &Uuid::now_v7().simple().to_string()[20..]
    );
    gh.create_branch(&token, &owner, &name, &base, &branch)
        .await
        .map_err(|e| github_error(&e))?;
    let who = match &t.actor {
        Actor::User { .. } => t.user.email.clone(),
        Actor::System { label } => label.to_string(),
    };
    let commit = gh
        .commit_file(
            &token,
            Repo {
                owner: &owner,
                name: &name,
            },
            &current,
            &b.content,
            &branch,
            title,
        )
        .await
        .map_err(|e| github_error(&e))?;
    let ai_note = match &b.ai_model {
        Some(m) => format!(
            "Proposed with AI assistance in ReleaseMind (`{m}`), reviewed and opened by {who}.\n\n"
        ),
        None => format!("Opened from ReleaseMind by {who}.\n\n"),
    };
    let body = format!(
        "{ai_note}**Instruction**\n\n> {}\n\nChanged file: `{}`\n\nReleaseMind never merges pull requests; review and merge as usual.",
        b.instruction.as_deref().unwrap_or("(none)").replace('\n', "\n> "),
        b.path
    );
    let pr = gh
        .open_pull(
            &token,
            Repo {
                owner: &owner,
                name: &name,
            },
            title,
            &branch,
            &base,
            &body,
        )
        .await
        .map_err(|e| github_error(&e))?;
    let detail = json!({ "repository": format!("{owner}/{name}"), "number": pr["number"], "url": pr["html_url"], "branch": branch, "path": b.path, "commit": commit, "ai_assisted": b.ai_model.is_some(), "model": b.ai_model });
    persistence::github::record_pull_opened(
        &s.pool,
        t.scope,
        &t.actor,
        b.project_id,
        detail.clone(),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(detail)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unfence_strips_one_outer_fence_only() {
        assert_eq!(unfence("```rust\nfn a() {}\n```"), "fn a() {}\n");
        assert_eq!(unfence("plain\n"), "plain\n");
        assert_eq!(
            unfence("# Title\n```\ncode\n```\n"),
            "# Title\n```\ncode\n```\n"
        );
    }
    #[test]
    fn only_text_files_are_offered() {
        assert!(is_text_path("README.md"));
        assert!(is_text_path("src/lib.rs"));
        assert!(is_text_path("Makefile"));
        assert!(!is_text_path("logo.png"));
        assert!(!is_text_path("app.exe"));
    }
}
