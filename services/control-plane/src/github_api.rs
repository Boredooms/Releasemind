//! GitHub connection as a signed-in user sees it: install status, repository mapping, live pull requests with their
//! checks, and enrichment of a release. The repository always comes from the project (`owner/name`), never from code.

use crate::error::ApiError;
use crate::extract::{AppState, Tenant};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use domain::Permission;
use integrations::github::{ci_status_from, GithubApp, GithubError};
use persistence::github as store;
use persistence::integrations as integ;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;
use uuid::Uuid;

type S = State<Arc<AppState>>;

pub(crate) fn github_error(e: &GithubError) -> ApiError {
    match e {
        GithubError::Unauthorized | GithubError::InvalidKey => ApiError::new(
            StatusCode::BAD_GATEWAY,
            "github.app_unauthorized",
            "GitHub rejected the ReleaseMind app credentials.",
        ),
        GithubError::NotFound => ApiError::new(
            StatusCode::NOT_FOUND,
            "github.not_found",
            "GitHub could not find that resource, or the app cannot see it.",
        ),
        GithubError::RateLimited { .. } => {
            let mut a = ApiError::new(
                StatusCode::TOO_MANY_REQUESTS,
                "github.rate_limited",
                "GitHub is rate limiting requests.",
            );
            a.retryable = true;
            a
        }
        GithubError::Unavailable(_) | GithubError::Timeout | GithubError::Transport => {
            let mut a = ApiError::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "github.unreachable",
                "GitHub is unreachable.",
            );
            a.retryable = true;
            a
        }
        GithubError::InvalidResponse(_) => ApiError::new(
            StatusCode::BAD_GATEWAY,
            "github.invalid_response",
            "GitHub returned an unexpected response.",
        ),
    }
}

pub(crate) fn app(s: &AppState) -> Result<&Arc<GithubApp>, ApiError> {
    s.github.as_ref().ok_or_else(|| {
        ApiError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "github.not_configured",
            "GitHub needs GITHUB_APP_ID and GITHUB_PRIVATE_KEY to be set.",
        )
    })
}

pub(crate) async fn repository(
    s: &AppState,
    t: &Tenant,
    project: Uuid,
) -> Result<(String, String), ApiError> {
    let full = store::repository_of(&s.pool, t.scope, project)
        .await?
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "github.repository_not_set",
                "Set the project's repository (owner/name) first.",
            )
        })?;
    let (o, n) = full
        .split_once('/')
        .ok_or_else(|| ApiError::validation("repository", "owner/name"))?;
    Ok((o.to_string(), n.to_string()))
}

#[derive(Deserialize)]
pub struct ProjectQuery {
    pub project_id: Uuid,
}

pub async fn status(
    State(s): S,
    t: Tenant,
    Query(q): Query<ProjectQuery>,
) -> Result<Json<Value>, ApiError> {
    t.require(Permission::ProjectRead)?;
    let repo = store::repository_of(&s.pool, t.scope, q.project_id).await?;
    let Some(gh) = s.github.as_ref() else {
        return Ok(Json(
            json!({ "configured": false, "missing": ["GITHUB_APP_ID", "GITHUB_PRIVATE_KEY"], "repository": repo, "installed": false }),
        ));
    };
    let info = gh.app_info().await.map_err(|e| github_error(&e))?;
    let Some(full) = repo else {
        return Ok(Json(
            json!({ "configured": true, "app": { "slug": info["slug"], "name": info["name"] }, "repository": null, "installed": false, "reason": "repository_not_set" }),
        ));
    };
    let (owner, name) = full.split_once('/').unwrap_or((&full, ""));
    let inst = gh
        .repo_installation(owner, name)
        .await
        .map_err(|e| github_error(&e))?;
    let integration = match &inst {
        Some(i) if t.role.can(Permission::IntegrationManage) => Some(
            integ::record_github_installation(
                &s.pool,
                t.scope,
                &t.actor,
                q.project_id,
                integ::GithubInstallation {
                    account: &i.account,
                    installation_id: i.id,
                    repository: &full,
                    selection: &i.repository_selection,
                },
            )
            .await?,
        ),
        _ => None,
    };
    Ok(Json(json!({
        "configured": true,
        "app": { "slug": info["slug"], "name": info["name"], "id": info["id"] },
        "repository": full,
        "installed": inst.is_some(),
        "installation": inst.as_ref().map(|i| json!({ "id": i.id, "account": i.account, "repository_selection": i.repository_selection, "events": i.events, "permissions": i.permissions })),
        "integration": integration,
    })))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RepoBody {
    pub repository_full_name: Option<String>,
}

pub async fn set_repository(
    State(s): S,
    t: Tenant,
    Path(project): Path<Uuid>,
    Json(b): Json<RepoBody>,
) -> Result<Json<Value>, ApiError> {
    let r = store::set_repository(
        &s.pool,
        t.scope,
        &t.actor,
        project,
        b.repository_full_name.as_deref().map(str::trim),
    )
    .await?;
    Ok(Json(json!({ "repository_full_name": r })))
}

fn pr_summary(p: &Value) -> Value {
    json!({
        "number": p["number"], "title": p["title"], "state": if p["merged_at"].is_null() { p["state"].clone() } else { json!("merged") },
        "author": p["user"]["login"], "head_sha": p["head"]["sha"], "branch": p["head"]["ref"], "url": p["html_url"], "updated_at": p["updated_at"],
    })
}

pub async fn pulls(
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
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::CONFLICT,
                "github.not_installed",
                "The ReleaseMind GitHub App is not installed on this repository.",
            )
        })?;
    let token = gh
        .installation_token(inst.id)
        .await
        .map_err(|e| github_error(&e))?;
    let list = gh
        .list_pulls(&token, &owner, &name, 10)
        .await
        .map_err(|e| github_error(&e))?;
    let mut items = vec![];
    for p in &list {
        let sha = p["head"]["sha"].as_str().unwrap_or_default();
        let checks = gh
            .check_runs(&token, &owner, &name, sha)
            .await
            .map_err(|e| github_error(&e))?;
        let runs = gh
            .workflow_runs(&token, &owner, &name, sha)
            .await
            .map_err(|e| github_error(&e))?;
        let mut item = pr_summary(p);
        item["ci_status"] = json!(ci_status_from(&checks, &runs));
        item["checks"] = json!(checks.iter().map(|c| json!({ "name": c["name"], "status": c["status"], "conclusion": c["conclusion"], "url": c["html_url"] })).collect::<Vec<_>>());
        item["workflow_runs"] = json!(runs.iter().map(|w| json!({ "name": w["name"], "status": w["status"], "conclusion": w["conclusion"], "url": w["html_url"] })).collect::<Vec<_>>());
        items.push(item);
    }
    Ok(Json(
        json!({ "repository": format!("{owner}/{name}"), "items": items }),
    ))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnrichBody {
    pub project_id: Uuid,
    pub release_id: Uuid,
    pub pull_number: i64,
}

/// Pulls one pull request (files, checks, workflow runs) from GitHub and links it to the release.
pub async fn enrich(
    State(s): S,
    t: Tenant,
    Json(b): Json<EnrichBody>,
) -> Result<Json<Value>, ApiError> {
    t.require(Permission::ReleaseCreate)?;
    let gh = app(&s)?;
    let (owner, name) = repository(&s, &t, b.project_id).await?;
    let inst = gh
        .repo_installation(&owner, &name)
        .await
        .map_err(|e| github_error(&e))?
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::CONFLICT,
                "github.not_installed",
                "The ReleaseMind GitHub App is not installed on this repository.",
            )
        })?;
    let token = gh
        .installation_token(inst.id)
        .await
        .map_err(|e| github_error(&e))?;
    let pull = gh
        .pull(&token, &owner, &name, b.pull_number)
        .await
        .map_err(|e| github_error(&e))?;
    let sha = pull["head"]["sha"].as_str().unwrap_or_default().to_string();
    let files = gh
        .pull_files(&token, &owner, &name, b.pull_number)
        .await
        .map_err(|e| github_error(&e))?;
    let checks = gh
        .check_runs(&token, &owner, &name, &sha)
        .await
        .map_err(|e| github_error(&e))?;
    let runs = gh
        .workflow_runs(&token, &owner, &name, &sha)
        .await
        .map_err(|e| github_error(&e))?;
    Ok(Json(
        store::link_pull(
            &s.pool,
            t.scope,
            &t.actor,
            b.release_id,
            store::PullInput {
                pull,
                files,
                checks,
                workflow_runs: runs,
            },
        )
        .await?,
    ))
}

pub async fn release_changes(
    State(s): S,
    t: Tenant,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    t.require(Permission::ReleaseRead)?;
    Ok(Json(
        json!({ "items": store::list_changes(&s.pool, t.scope, id).await? }),
    ))
}
/// Repositories the ReleaseMind GitHub App can see, across its installations, so a project can pick one
/// instead of typing it. Requires `integration:manage`.
pub async fn repositories(State(s): S, t: Tenant) -> Result<Json<Value>, ApiError> {
    t.require(Permission::IntegrationManage)?;
    let gh = app(&s)?;
    let info = gh.app_info().await.map_err(|e| github_error(&e))?;
    let mut items = vec![];
    for inst in gh.installations().await.map_err(|e| github_error(&e))? {
        let Some(id) = inst["id"].as_i64() else {
            continue;
        };
        let token = gh
            .installation_token(id)
            .await
            .map_err(|e| github_error(&e))?;
        for r in gh
            .installation_repositories(&token)
            .await
            .map_err(|e| github_error(&e))?
        {
            items.push(json!({
                "full_name": r["full_name"], "private": r["private"], "default_branch": r["default_branch"],
                "html_url": r["html_url"], "pushed_at": r["pushed_at"], "installation_id": id, "account": inst["account"]["login"],
            }));
        }
    }
    Ok(Json(
        json!({ "app": { "slug": info["slug"], "name": info["name"], "html_url": info["html_url"] }, "items": items }),
    ))
}
