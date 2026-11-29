//! GitHub enrichment: linking pull requests, commits, check runs and workflow runs to releases.
//!
//! Inputs are either webhook deliveries (already HMAC-verified and de-duplicated by delivery id at the ingress) or a
//! user-triggered pull from the GitHub API. Both end in the same idempotent upsert keyed by
//! `(release_id, provider, commit_sha)`, so a replayed delivery or a repeated click changes nothing.

use crate::audit::{write_audit, Actor, AuditEntry};
use crate::error::{RepoError, RepoResult};
use crate::tenant::{begin, begin_unscoped, Tx};
use domain::{OrganizationScope, Permission};
use integrations::github::ci_status_from;
use serde_json::{json, Value};
use sqlx::{PgPool, Row};
use uuid::Uuid;

const SYSTEM: Actor = Actor::System {
    label: "github-app",
};

#[derive(Debug, Clone)]
pub struct Delivery {
    pub id: Uuid,
    pub event_type: String,
    pub delivery_id: String,
    pub payload: Value,
}

#[derive(Debug, Clone, Default)]
pub struct ChangeInput {
    pub pr_number: Option<i32>,
    pub commit_sha: String,
    pub title: Option<String>,
    pub author: Option<String>,
    pub files_changed: Option<i32>,
    pub additions: Option<i32>,
    pub deletions: Option<i32>,
    pub changed_paths: Option<Vec<String>>,
    pub pr_state: Option<String>,
    pub pr_url: Option<String>,
    pub base_branch: Option<String>,
    pub checks: Option<Vec<Value>>,
    pub workflow_runs: Option<Vec<Value>>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Processed {
    /// Linked or updated `n` change rows.
    Linked(usize),
    /// Valid delivery with nothing to do (ping, installation, push, unknown repository, no open release).
    Ignored(&'static str),
}

pub async fn claim_deliveries(pool: &PgPool, limit: i32) -> RepoResult<Vec<Delivery>> {
    let mut tx = begin_unscoped(pool).await?;
    let rows = crate::q("SELECT id, event_type, delivery_id, payload FROM webhook_claim($1)")
        .bind(limit)
        .fetch_all(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(rows
        .into_iter()
        .map(|r| Delivery {
            id: r.get("id"),
            event_type: r.get("event_type"),
            delivery_id: r.get("delivery_id"),
            payload: r.get("payload"),
        })
        .collect())
}

async fn mark(pool: &PgPool, id: Uuid, org: Option<Uuid>, error: Option<&str>) -> RepoResult<()> {
    let mut tx = begin_unscoped(pool).await?;
    crate::q("SELECT webhook_mark_processed($1,$2,$3)")
        .bind(id)
        .bind(org)
        .bind(error)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

async fn projects_for(pool: &PgPool, full_name: &str) -> RepoResult<Vec<(Uuid, Uuid)>> {
    let mut tx = begin_unscoped(pool).await?;
    let rows = crate::q("SELECT organization_id, project_id FROM projects_for_repository($1)")
        .bind(full_name)
        .fetch_all(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(rows
        .into_iter()
        .map(|r| (r.get("organization_id"), r.get("project_id")))
        .collect())
}

/// The newest release of the project that has not finished.
async fn open_release(tx: &mut Tx, project_id: Uuid) -> RepoResult<Option<Uuid>> {
    let r = crate::q(
        "SELECT id FROM releases WHERE project_id = $1 AND deleted_at IS NULL AND status NOT IN ('completed','cancelled','rolled_back','failed') ORDER BY created_at DESC LIMIT 1",
    )
    .bind(project_id)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(r.map(|r| r.get("id")))
}

/// Idempotent upsert. Returns true when a new row was created.
pub async fn upsert_change(
    tx: &mut Tx,
    scope: OrganizationScope,
    release_id: Uuid,
    c: &ChangeInput,
) -> RepoResult<bool> {
    let paths = c
        .changed_paths
        .as_ref()
        .map(|p| json!(p.iter().take(500).collect::<Vec<_>>()));
    let ci = match (&c.checks, &c.workflow_runs) {
        (None, None) => None,
        (a, b) => Some(ci_status_from(
            a.as_deref().unwrap_or(&[]),
            b.as_deref().unwrap_or(&[]),
        )),
    };
    let row = crate::q(
        "INSERT INTO release_changes (id, organization_id, release_id, provider, pr_number, commit_sha, title, author, files_changed, additions, deletions, changed_paths, \
         ci_status, pr_state, pr_url, base_branch, checks, workflow_runs) VALUES ($1,$2,$3,'github',$4,$5,$6,$7,$8,$9,$10,$11,COALESCE($12,'unknown'),$13,$14,$15,$16,$17) \
         ON CONFLICT (release_id, provider, commit_sha) DO UPDATE SET \
           pr_number = COALESCE(EXCLUDED.pr_number, release_changes.pr_number), title = COALESCE(EXCLUDED.title, release_changes.title), author = COALESCE(EXCLUDED.author, release_changes.author), \
           files_changed = COALESCE(EXCLUDED.files_changed, release_changes.files_changed), additions = COALESCE(EXCLUDED.additions, release_changes.additions), \
           deletions = COALESCE(EXCLUDED.deletions, release_changes.deletions), changed_paths = COALESCE(EXCLUDED.changed_paths, release_changes.changed_paths), \
           ci_status = COALESCE($12, release_changes.ci_status), pr_state = COALESCE(EXCLUDED.pr_state, release_changes.pr_state), pr_url = COALESCE(EXCLUDED.pr_url, release_changes.pr_url), \
           base_branch = COALESCE(EXCLUDED.base_branch, release_changes.base_branch), checks = COALESCE(EXCLUDED.checks, release_changes.checks), \
           workflow_runs = COALESCE(EXCLUDED.workflow_runs, release_changes.workflow_runs) \
         RETURNING (xmax = 0) AS created",
    )
    .bind(Uuid::now_v7())
    .bind(scope.id())
    .bind(release_id)
    .bind(c.pr_number)
    .bind(&c.commit_sha)
    .bind(c.title.as_deref().map(|t| t.chars().take(300).collect::<String>()))
    .bind(&c.author)
    .bind(c.files_changed)
    .bind(c.additions)
    .bind(c.deletions)
    .bind(paths)
    .bind(ci)
    .bind(&c.pr_state)
    .bind(&c.pr_url)
    .bind(&c.base_branch)
    .bind(c.checks.as_ref().map(|v| json!(v)))
    .bind(c.workflow_runs.as_ref().map(|v| json!(v)))
    .fetch_one(&mut **tx)
    .await?;
    let created: bool = row.get("created");
    if created {
        write_audit(
            tx,
            scope.id(),
            AuditEntry {
                actor: &SYSTEM,
                action: "release.change_linked",
                subject_type: "release",
                subject_id: Some(release_id),
                release_id: Some(release_id),
                before: None,
                after: Some(json!({ "pr_number": c.pr_number, "commit_sha": c.commit_sha, "author": c.author })),
                correlation_id: Uuid::now_v7(),
            },
        )
        .await?;
    }
    Ok(created)
}

fn str_of<'a>(v: &'a Value, path: &[&str]) -> Option<&'a str> {
    let mut cur = v;
    for p in path {
        cur = cur.get(*p)?;
    }
    cur.as_str()
}

fn pull_change(pr: &Value) -> Option<ChangeInput> {
    let sha = str_of(pr, &["head", "sha"])?.to_string();
    let state = if pr["merged"].as_bool() == Some(true) || !pr["merged_at"].is_null() {
        "merged"
    } else if pr["state"].as_str() == Some("closed") {
        "closed"
    } else {
        "open"
    };
    Some(ChangeInput {
        pr_number: pr["number"].as_i64().map(|n| n as i32),
        commit_sha: sha,
        title: pr["title"].as_str().map(String::from),
        author: str_of(pr, &["user", "login"]).map(String::from),
        files_changed: pr["changed_files"].as_i64().map(|n| n as i32),
        additions: pr["additions"].as_i64().map(|n| n as i32),
        deletions: pr["deletions"].as_i64().map(|n| n as i32),
        pr_state: Some(state.into()),
        pr_url: pr["html_url"].as_str().map(String::from),
        base_branch: str_of(pr, &["base", "ref"]).map(String::from),
        ..ChangeInput::default()
    })
}

/// Merges one check run or workflow run into the stored array (by id) and re-derives the roll-up.
async fn merge_run(
    tx: &mut Tx,
    project_ids: &[Uuid],
    sha: &str,
    key: &str,
    run: Value,
) -> RepoResult<usize> {
    let id = run["id"].as_i64();
    let rows = crate::q(
        "SELECT c.id, c.checks, c.workflow_runs FROM release_changes c JOIN releases r ON r.id = c.release_id WHERE c.commit_sha = $1 AND r.project_id = ANY($2) FOR UPDATE OF c",
    )
    .bind(sha)
    .bind(project_ids)
    .fetch_all(&mut **tx)
    .await?;
    for row in &rows {
        let mut checks: Vec<Value> = row
            .get::<Option<Value>, _>("checks")
            .and_then(|v| v.as_array().cloned())
            .unwrap_or_default();
        let mut wf: Vec<Value> = row
            .get::<Option<Value>, _>("workflow_runs")
            .and_then(|v| v.as_array().cloned())
            .unwrap_or_default();
        let list = if key == "check" { &mut checks } else { &mut wf };
        list.retain(|x| x["id"].as_i64() != id);
        list.push(run.clone());
        let ci = ci_status_from(&checks, &wf);
        crate::q("UPDATE release_changes SET checks = $2, workflow_runs = $3, ci_status = $4 WHERE id = $1")
            .bind(row.get::<Uuid, _>("id"))
            .bind(json!(checks))
            .bind(json!(wf))
            .bind(ci)
            .execute(&mut **tx)
            .await?;
    }
    Ok(rows.len())
}

fn slim_check(c: &Value) -> Value {
    json!({ "id": c["id"], "name": c["name"], "status": c["status"], "conclusion": c["conclusion"], "url": c["html_url"] })
}

fn slim_run(w: &Value) -> Value {
    json!({ "id": w["id"], "name": w["name"], "status": w["status"], "conclusion": w["conclusion"], "url": w["html_url"], "event": w["event"] })
}

/// Handles one verified delivery. Marks it processed (with the organisation, once known) whatever the outcome,
/// recording any error text, so a poison delivery cannot block the queue.
pub async fn process_delivery(pool: &PgPool, d: &Delivery) -> RepoResult<Processed> {
    let result = process_inner(pool, d).await;
    match &result {
        Ok((_, org)) => mark(pool, d.id, *org, None).await?,
        Err(e) => mark(pool, d.id, None, Some(&e.to_string())).await?,
    }
    result.map(|(p, _)| p)
}

async fn process_inner(pool: &PgPool, d: &Delivery) -> RepoResult<(Processed, Option<Uuid>)> {
    let repo = str_of(&d.payload, &["repository", "full_name"]);
    let (Some(repo), true) = (
        repo,
        matches!(
            d.event_type.as_str(),
            "pull_request" | "check_run" | "workflow_run"
        ),
    ) else {
        return Ok((Processed::Ignored("event_not_used"), None));
    };
    let targets = projects_for(pool, repo).await?;
    if targets.is_empty() {
        return Ok((Processed::Ignored("repository_not_tracked"), None));
    }
    let mut linked = 0;
    let mut org_seen = None;
    // one tenant at a time; a repository can be tracked by projects in several organisations
    let mut by_org: std::collections::BTreeMap<Uuid, Vec<Uuid>> = Default::default();
    for (o, p) in targets {
        by_org.entry(o).or_default().push(p);
    }
    for (org, projects) in by_org {
        let scope = OrganizationScope::new(org);
        let mut tx = begin(pool, scope).await?;
        match d.event_type.as_str() {
            "pull_request" => {
                let action = d.payload["action"].as_str().unwrap_or("");
                if matches!(
                    action,
                    "opened"
                        | "reopened"
                        | "synchronize"
                        | "edited"
                        | "ready_for_review"
                        | "closed"
                ) {
                    if let Some(change) = pull_change(&d.payload["pull_request"]) {
                        for p in &projects {
                            if let Some(rel) = open_release(&mut tx, *p).await? {
                                upsert_change(&mut tx, scope, rel, &change).await?;
                                linked += 1;
                            }
                        }
                    }
                }
            }
            "check_run" => {
                if let (Some(sha), run) = (
                    str_of(&d.payload, &["check_run", "head_sha"]),
                    slim_check(&d.payload["check_run"]),
                ) {
                    linked += merge_run(&mut tx, &projects, sha, "check", run).await?;
                }
            }
            "workflow_run" => {
                if let (Some(sha), run) = (
                    str_of(&d.payload, &["workflow_run", "head_sha"]),
                    slim_run(&d.payload["workflow_run"]),
                ) {
                    linked += merge_run(&mut tx, &projects, sha, "workflow", run).await?;
                }
            }
            _ => {}
        }
        tx.commit().await?;
        org_seen = Some(org);
    }
    Ok((
        if linked > 0 {
            Processed::Linked(linked)
        } else {
            Processed::Ignored("no_open_release_or_change")
        },
        org_seen,
    ))
}

// ------------------------------------------------------- user-triggered enrichment

#[derive(Debug, Clone)]
pub struct PullInput {
    pub pull: Value,
    pub files: Vec<String>,
    pub checks: Vec<Value>,
    pub workflow_runs: Vec<Value>,
}

/// Links one pull request the user chose (fetched live from GitHub by the caller) to a release.
pub async fn link_pull(
    pool: &PgPool,
    scope: OrganizationScope,
    actor: &Actor,
    release_id: Uuid,
    p: PullInput,
) -> RepoResult<Value> {
    if let Actor::User { role, .. } = actor {
        if !role.can(Permission::ReleaseCreate) {
            return Err(RepoError::Forbidden("release:create"));
        }
    }
    let mut change = pull_change(&p.pull).ok_or_else(|| {
        RepoError::Validation("validation.failed: pull request has no head commit".into())
    })?;
    change.changed_paths = Some(p.files);
    change.checks = Some(p.checks.iter().map(slim_check).collect());
    change.workflow_runs = Some(p.workflow_runs.iter().map(slim_run).collect());
    let mut tx = begin(pool, scope).await?;
    crate::q("SELECT 1 FROM releases WHERE id = $1 AND deleted_at IS NULL")
        .bind(release_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(RepoError::NotFound)?;
    let created = upsert_change(&mut tx, scope, release_id, &change).await?;
    let row = crate::q("SELECT to_jsonb(c) - 'organization_id' AS j FROM release_changes c WHERE release_id = $1 AND provider = 'github' AND commit_sha = $2").bind(release_id).bind(&change.commit_sha).fetch_one(&mut *tx).await?;
    tx.commit().await?;
    Ok(json!({ "created": created, "change": row.get::<Value, _>("j") }))
}

pub async fn list_changes(
    pool: &PgPool,
    scope: OrganizationScope,
    release_id: Uuid,
) -> RepoResult<Vec<Value>> {
    let mut tx = begin(pool, scope).await?;
    crate::q("SELECT 1 FROM releases WHERE id = $1 AND deleted_at IS NULL")
        .bind(release_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(RepoError::NotFound)?;
    let rows = crate::q("SELECT to_jsonb(c) - 'organization_id' AS j FROM release_changes c WHERE release_id = $1 ORDER BY created_at DESC LIMIT 200").bind(release_id).fetch_all(&mut *tx).await?;
    tx.commit().await?;
    Ok(rows.into_iter().map(|r| r.get("j")).collect())
}

/// Sets which repository (`owner/name`) a project tracks. Read from here, never hardcoded.
pub async fn set_repository(
    pool: &PgPool,
    scope: OrganizationScope,
    actor: &Actor,
    project_id: Uuid,
    full_name: Option<&str>,
) -> RepoResult<Option<String>> {
    if let Actor::User { role, .. } = actor {
        if !role.can(Permission::ProjectUpdate) {
            return Err(RepoError::Forbidden("project:update"));
        }
    }
    if let Some(n) = full_name {
        let ok = n
            .split_once('/')
            .is_some_and(|(o, r)| !o.is_empty() && !r.is_empty() && !r.contains('/'))
            && n.len() <= 140
            && n.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'/'));
        if !ok {
            return Err(RepoError::Validation(
                "validation.failed: repository must look like owner/name".into(),
            ));
        }
    }
    let mut tx = begin(pool, scope).await?;
    let before: Option<String> = crate::q(
        "SELECT repository_full_name FROM projects WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(project_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(RepoError::NotFound)?
    .get("repository_full_name");
    crate::q("UPDATE projects SET repository_full_name = $2 WHERE id = $1")
        .bind(project_id)
        .bind(full_name)
        .execute(&mut *tx)
        .await?;
    write_audit(
        &mut tx,
        scope.id(),
        AuditEntry {
            actor,
            action: "project.updated",
            subject_type: "project",
            subject_id: Some(project_id),
            release_id: None,
            before: Some(json!({ "repository_full_name": before })),
            after: Some(json!({ "repository_full_name": full_name })),
            correlation_id: Uuid::now_v7(),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(full_name.map(String::from))
}

pub async fn repository_of(
    pool: &PgPool,
    scope: OrganizationScope,
    project_id: Uuid,
) -> RepoResult<Option<String>> {
    let mut tx = begin(pool, scope).await?;
    let r =
        crate::q("SELECT repository_full_name FROM projects WHERE id = $1 AND deleted_at IS NULL")
            .bind(project_id)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(RepoError::NotFound)?;
    tx.commit().await?;
    Ok(r.get("repository_full_name"))
}

/// Audit for a pull request opened through ReleaseMind. `ai_assisted` marks AI-proposed content that a person reviewed.
pub async fn record_pull_opened(
    pool: &PgPool,
    scope: OrganizationScope,
    actor: &Actor,
    project_id: Uuid,
    detail: Value,
) -> RepoResult<()> {
    let mut tx = begin(pool, scope).await?;
    crate::q("SELECT 1 FROM projects WHERE id = $1 AND deleted_at IS NULL")
        .bind(project_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(RepoError::NotFound)?;
    write_audit(
        &mut tx,
        scope.id(),
        AuditEntry {
            actor,
            action: "github.pull_request.opened",
            subject_type: "project",
            subject_id: Some(project_id),
            release_id: None,
            before: None,
            after: Some(detail),
            correlation_id: Uuid::now_v7(),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
