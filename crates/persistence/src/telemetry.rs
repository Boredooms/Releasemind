//! Telemetry: API-key authentication, idempotent ingest, window closing and guardrail decisions.
//!
//! Evidence flow: `telemetry_events` -> `telemetry_windows` -> `release_decisions` -> (approval request |
//! authorised next stage | pause + incident). All of it for one window commits in a single transaction.

use crate::approvals::request_stage_approval_tx;
use crate::audit::{enqueue_outbox, write_audit, Actor, AuditEntry, OutboxEvent};
use crate::error::{RepoError, RepoResult};
use crate::releases::apply_command_tx;
use crate::tenant::{begin, begin_unscoped};
use base64::Engine;
use chrono::{DateTime, Duration, Utc};
use domain::policy::PolicySnapshot;
use domain::{Command, OrganizationScope};
use policy_engine::{
    compute_window, evaluate, EvaluationContext, EventSample, Source, Thresholds, Variant,
};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Row};
use uuid::Uuid;

/// Consecutive passing windows required before a stage auto-advances (docs/adr/adr-021-pass-streak-hysteresis.md).
pub const PASS_STREAK_REQUIRED: usize = 2;

const SYSTEM: Actor = Actor::System {
    label: "telemetry-engine",
};

// ---------------------------------------------------------------- API keys

#[derive(Debug, Clone, Copy)]
pub struct ApiKeyAuth {
    pub key_id: Uuid,
    pub organization_id: Uuid,
    pub project_id: Uuid,
}

#[derive(Debug, PartialEq, Eq)]
pub enum KeyError {
    /// Unknown prefix, wrong secret or malformed key (indistinguishable on purpose).
    Invalid,
    Revoked,
}

pub fn hash_key(full: &str) -> String {
    format!("{:x}", Sha256::digest(full.as_bytes()))
}

/// `rm_tel_<8-char prefix>_<secret>`; returns (full key, prefix, hash). The full key is shown once.
pub fn generate_api_key() -> (String, String, String) {
    let prefix: String = Uuid::new_v4().simple().to_string()[..8].to_string();
    let mut raw = [0u8; 32];
    raw[..16].copy_from_slice(Uuid::new_v4().as_bytes());
    raw[16..].copy_from_slice(Uuid::new_v4().as_bytes());
    let secret = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(raw);
    let full = format!("rm_tel_{prefix}_{secret}");
    let hash = hash_key(&full);
    (full, prefix, hash)
}

pub async fn create_api_key(
    pool: &PgPool,
    scope: OrganizationScope,
    actor: &Actor,
    project_id: Uuid,
    name: &str,
) -> RepoResult<(Value, String)> {
    if let Actor::User { role, .. } = actor {
        if !role.can(domain::Permission::ApikeyManage) {
            return Err(RepoError::Forbidden("apikey:manage"));
        }
    }
    let (full, prefix, hash) = generate_api_key();
    let id = Uuid::now_v7();
    let created_by = match actor {
        Actor::User { id, .. } => Some(*id),
        Actor::System { .. } => None,
    };
    let mut tx = begin(pool, scope).await?;
    crate::q("INSERT INTO api_keys (id, organization_id, project_id, name, prefix, key_hash, created_by) VALUES ($1,$2,$3,$4,$5,$6,$7)")
        .bind(id)
        .bind(scope.id())
        .bind(project_id)
        .bind(name)
        .bind(&prefix)
        .bind(&hash)
        .bind(created_by)
        .execute(&mut *tx)
        .await?;
    write_audit(
        &mut tx,
        scope.id(),
        AuditEntry {
            actor,
            action: "apikey.created",
            subject_type: "apikey",
            subject_id: Some(id),
            release_id: None,
            before: None,
            after: Some(json!({ "name": name, "prefix": prefix, "project_id": project_id })),
            correlation_id: Uuid::now_v7(),
        },
    )
    .await?;
    tx.commit().await?;
    Ok((
        json!({ "id": id, "name": name, "prefix": prefix, "project_id": project_id }),
        full,
    ))
}

pub async fn authenticate(pool: &PgPool, bearer: &str) -> RepoResult<Result<ApiKeyAuth, KeyError>> {
    let Some(rest) = bearer.strip_prefix("rm_tel_") else {
        return Ok(Err(KeyError::Invalid));
    };
    let Some((prefix, secret)) = rest.split_once('_') else {
        return Ok(Err(KeyError::Invalid));
    };
    if prefix.len() != 8 || secret.is_empty() {
        return Ok(Err(KeyError::Invalid));
    }
    let mut tx = begin_unscoped(pool).await?;
    let row =
        crate::q("SELECT key_id, organization_id, project_id, revoked FROM api_key_lookup($1,$2)")
            .bind(prefix)
            .bind(hash_key(bearer))
            .fetch_optional(&mut *tx)
            .await?;
    let out = match row {
        None => Err(KeyError::Invalid),
        Some(r) if r.get::<bool, _>("revoked") => Err(KeyError::Revoked),
        Some(r) => {
            let key_id: Uuid = r.get("key_id");
            crate::q("SELECT api_key_touch($1)")
                .bind(key_id)
                .execute(&mut *tx)
                .await?;
            Ok(ApiKeyAuth {
                key_id,
                organization_id: r.get("organization_id"),
                project_id: r.get("project_id"),
            })
        }
    };
    tx.commit().await?;
    Ok(out)
}

// ---------------------------------------------------------------- ingest

#[derive(Debug, Clone)]
pub struct IncomingEvent {
    pub event_id: Uuid,
    pub event_type: String,
    pub release_id: Option<Uuid>,
    pub identity_id: Option<String>,
    pub variant: Option<String>,
    pub feature_key: Option<String>,
    pub latency_ms: Option<i64>,
    pub success: bool,
    pub occurred_at: DateTime<Utc>,
    pub source: Option<String>,
    pub attributes: Option<Value>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct IngestResult {
    pub accepted: usize,
    pub rejected: usize,
    pub duplicates: usize,
    /// (index in the batch, error code)
    pub errors: Vec<(usize, &'static str)>,
}

const PII_KEYS: [&str; 4] = ["email", "phone", "ssn", "card"];

/// Field rules from docs/09-observability/telemetry-event-contract.md.
pub fn validate(e: &IncomingEvent, now: DateTime<Utc>) -> Result<(), &'static str> {
    let t = e.event_type.as_bytes();
    let type_ok = (2..=64).contains(&t.len())
        && t[0].is_ascii_lowercase()
        && t.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'_' || *c == b'.');
    if !type_ok {
        return Err("telemetry.invalid_schema");
    }
    if matches!(e.latency_ms, Some(l) if !(0..=600_000).contains(&l)) {
        return Err("telemetry.invalid_latency");
    }
    if (e.occurred_at - now).num_seconds().abs() > 300 {
        return Err("telemetry.stale_event");
    }
    if matches!(&e.variant, Some(v) if !matches!(v.as_str(), "control" | "treatment")) {
        return Err("telemetry.invalid_schema");
    }
    if matches!(&e.source, Some(s) if !matches!(s.as_str(), "application" | "synthetic" | "integration"))
    {
        return Err("telemetry.invalid_schema");
    }
    if matches!(&e.identity_id, Some(i) if i.len() > 128) {
        return Err("telemetry.invalid_schema");
    }
    if let Some(a) = &e.attributes {
        match a {
            Value::Object(m)
                if m.len() <= 32 && m.values().all(|v| !v.is_array() && !v.is_object()) => {}
            _ => return Err("telemetry.invalid_schema"),
        }
    }
    Ok(())
}

/// Removes attribute keys that look like personal data. Values are never inspected or logged.
pub fn strip_pii(attrs: &Value) -> Value {
    match attrs {
        Value::Object(m) => Value::Object(
            m.iter()
                .filter(|(k, _)| {
                    let k = k.to_ascii_lowercase();
                    !PII_KEYS.iter().any(|p| k.contains(p))
                })
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect::<Map<_, _>>(),
        ),
        other => other.clone(),
    }
}

/// `sha256(org_salt || identity_id)`; the raw identity is never stored.
pub fn hash_identity(salt: &str, org: Uuid, identity: &str) -> String {
    format!(
        "{:x}",
        Sha256::digest(format!("{salt}|{org}|{identity}").as_bytes())
    )
}

pub async fn ingest(
    pool: &PgPool,
    auth: ApiKeyAuth,
    identity_salt: &str,
    events: Vec<IncomingEvent>,
    now: DateTime<Utc>,
) -> RepoResult<IngestResult> {
    let scope = OrganizationScope::new(auth.organization_id);
    let mut result = IngestResult::default();
    let mut valid: Vec<(usize, &IncomingEvent)> = vec![];
    for (i, e) in events.iter().enumerate() {
        match validate(e, now) {
            Ok(()) => valid.push((i, e)),
            Err(code) => {
                result.rejected += 1;
                result.errors.push((i, code));
            }
        }
    }
    if valid.is_empty() {
        return Ok(result);
    }
    let mut tx = begin(pool, scope).await?;

    // Attribution: a release must belong to the key's project; its active stage becomes the event's stage.
    let release_ids: Vec<Uuid> = {
        let mut v: Vec<Uuid> = valid.iter().filter_map(|(_, e)| e.release_id).collect();
        v.sort();
        v.dedup();
        v
    };
    let mut attribution: std::collections::HashMap<Uuid, (Uuid, Option<Uuid>)> = Default::default();
    if !release_ids.is_empty() {
        let rows = crate::q("SELECT id, project_id, current_stage_id FROM releases WHERE id = ANY($1) AND deleted_at IS NULL")
            .bind(&release_ids)
            .fetch_all(&mut *tx)
            .await?;
        for r in rows {
            attribution.insert(
                r.get("id"),
                (r.get("project_id"), r.get("current_stage_id")),
            );
        }
    }

    struct Row {
        e: IncomingEvent,
        stage: Option<Uuid>,
        release: Option<Uuid>,
    }
    let mut rows: Vec<(usize, Row)> = vec![];
    for (i, e) in valid {
        let (release, stage) = match e.release_id {
            None => (None, None),
            Some(rid) => match attribution.get(&rid) {
                Some((project, stage)) if *project == auth.project_id => (Some(rid), *stage),
                // unknown release id or a release of another project: never attributed across projects
                _ => {
                    result.rejected += 1;
                    result.errors.push((i, "telemetry.key_scope"));
                    continue;
                }
            },
        };
        rows.push((
            i,
            Row {
                e: e.clone(),
                stage,
                release,
            },
        ));
    }
    if rows.is_empty() {
        tx.commit().await?;
        return Ok(result);
    }

    // Dedupe: the id table is the arbiter, so a replayed event is counted once even across batches.
    let ids: Vec<Uuid> = rows.iter().map(|(_, r)| r.e.event_id).collect();
    let times: Vec<DateTime<Utc>> = rows.iter().map(|(_, r)| r.e.occurred_at).collect();
    let fresh: Vec<Uuid> = crate::q(
        "INSERT INTO telemetry_event_ids (event_id, occurred_at) SELECT * FROM UNNEST($1::uuid[], $2::timestamptz[]) \
         ON CONFLICT (event_id) DO NOTHING RETURNING event_id",
    )
    .bind(&ids)
    .bind(&times)
    .fetch_all(&mut *tx)
    .await?
    .into_iter()
    .map(|r| r.get("event_id"))
    .collect();
    let fresh: std::collections::HashSet<Uuid> = fresh.into_iter().collect();
    let mut seen_in_batch = std::collections::HashSet::new();
    let new_rows: Vec<&Row> = rows
        .iter()
        .filter(|(_, r)| fresh.contains(&r.e.event_id) && seen_in_batch.insert(r.e.event_id))
        .map(|(_, r)| r)
        .collect();
    result.duplicates += rows.len() - new_rows.len();

    if !new_rows.is_empty() {
        let col = |f: &dyn Fn(&Row) -> Option<String>| -> Vec<Option<String>> {
            new_rows.iter().map(|r| f(r)).collect()
        };
        let event_ids: Vec<Uuid> = new_rows.iter().map(|r| r.e.event_id).collect();
        let types: Vec<String> = new_rows.iter().map(|r| r.e.event_type.clone()).collect();
        let releases: Vec<Option<Uuid>> = new_rows.iter().map(|r| r.release).collect();
        let stages: Vec<Option<Uuid>> = new_rows.iter().map(|r| r.stage).collect();
        let identities = col(&|r| {
            r.e.identity_id
                .as_deref()
                .map(|i| hash_identity(identity_salt, auth.organization_id, i))
        });
        let variants = col(&|r| {
            Some(r.e.variant.clone().unwrap_or_else(|| {
                if r.release.is_some() {
                    "treatment".into()
                } else {
                    "none".into()
                }
            }))
        });
        let features = col(&|r| r.e.feature_key.clone());
        let latencies: Vec<Option<i32>> = new_rows
            .iter()
            .map(|r| r.e.latency_ms.map(|l| l as i32))
            .collect();
        let successes: Vec<bool> = new_rows.iter().map(|r| r.e.success).collect();
        let sources = col(&|r| Some(r.e.source.clone().unwrap_or_else(|| "application".into())));
        let attrs: Vec<Value> = new_rows
            .iter()
            .map(|r| {
                r.e.attributes
                    .as_ref()
                    .map(strip_pii)
                    .unwrap_or_else(|| json!({}))
            })
            .collect();
        let occurred: Vec<DateTime<Utc>> = new_rows.iter().map(|r| r.e.occurred_at).collect();
        let unattributed: Vec<bool> = new_rows.iter().map(|r| r.release.is_none()).collect();
        crate::q(
            "INSERT INTO telemetry_events (event_id, organization_id, project_id, release_id, stage_id, event_type, identity_hash, variant, \
             feature_key, latency_ms, success, source, attributes, occurred_at, unattributed) \
             SELECT t.event_id, $1, $2, t.release_id, t.stage_id, t.event_type, t.identity_hash, t.variant, t.feature_key, t.latency_ms, \
                    t.success, t.source, t.attributes, t.occurred_at, t.unattributed \
             FROM UNNEST($3::uuid[], $4::uuid[], $5::uuid[], $6::text[], $7::text[], $8::text[], $9::text[], $10::int[], $11::bool[], \
                         $12::text[], $13::jsonb[], $14::timestamptz[], $15::bool[]) \
                  AS t(event_id, release_id, stage_id, event_type, identity_hash, variant, feature_key, latency_ms, success, source, attributes, occurred_at, unattributed)",
        )
        .bind(auth.organization_id)
        .bind(auth.project_id)
        .bind(&event_ids)
        .bind(&releases)
        .bind(&stages)
        .bind(&types)
        .bind(&identities)
        .bind(&variants)
        .bind(&features)
        .bind(&latencies)
        .bind(&successes)
        .bind(&sources)
        .bind(&attrs)
        .bind(&occurred)
        .bind(&unattributed)
        .execute(&mut *tx)
        .await?;
        result.accepted += new_rows.len();
    }
    tx.commit().await?;
    Ok(result)
}

// ---------------------------------------------------------------- windows and decisions

#[derive(Debug, Clone)]
pub struct DueWindow {
    pub organization_id: Uuid,
    pub release_id: Uuid,
    pub stage_id: Uuid,
    pub window_started_at: DateTime<Utc>,
    pub window_closes_at: DateTime<Utc>,
}

pub async fn due_windows(
    pool: &PgPool,
    now: DateTime<Utc>,
    limit: i32,
) -> RepoResult<Vec<DueWindow>> {
    let mut tx = begin_unscoped(pool).await?;
    let rows = crate::q("SELECT organization_id, release_id, stage_id, window_started_at, window_closes_at FROM due_stage_windows($1,$2)")
        .bind(now)
        .bind(limit)
        .fetch_all(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(rows
        .into_iter()
        .map(|r| DueWindow {
            organization_id: r.get("organization_id"),
            release_id: r.get("release_id"),
            stage_id: r.get("stage_id"),
            window_started_at: r.get("window_started_at"),
            window_closes_at: r.get("window_closes_at"),
        })
        .collect())
}

#[derive(Debug, Clone, Copy)]
pub struct CloseConfig {
    /// `APP_ENV=production`: synthetic and mixed evidence cannot produce pass or block.
    pub production: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CloseOutcome {
    /// The window was already closed or the stage moved on; nothing was written.
    Skipped,
    Closed {
        result: String,
        reason: String,
        action: &'static str,
    },
}

fn thresholds_for(
    policy: &PolicySnapshot,
    overrides: Option<&Value>,
    window_snapshot_tightening_only: bool,
) -> Thresholds {
    let mut t = Thresholds {
        max_payment_failure_rate: policy.max_payment_failure_rate,
        max_error_rate: policy.max_error_rate,
        max_p95_latency_ms: i64::from(policy.max_p95_latency_ms),
        minimum_sample_count: i64::from(policy.minimum_sample_count),
    };
    if let Some(Value::Object(o)) = overrides {
        // Overrides may only tighten once a release has started; loosening values are ignored.
        let tighter = |new: Option<f64>, cur: f64, lower_is_tighter: bool| match new {
            Some(n)
                if !window_snapshot_tightening_only
                    || (lower_is_tighter && n <= cur)
                    || (!lower_is_tighter && n >= cur) =>
            {
                n
            }
            _ => cur,
        };
        t.max_payment_failure_rate = tighter(
            o.get("max_payment_failure_rate").and_then(Value::as_f64),
            t.max_payment_failure_rate,
            true,
        );
        t.max_error_rate = tighter(
            o.get("max_error_rate").and_then(Value::as_f64),
            t.max_error_rate,
            true,
        );
        t.max_p95_latency_ms = tighter(
            o.get("max_p95_latency_ms").and_then(Value::as_f64),
            t.max_p95_latency_ms as f64,
            true,
        ) as i64;
        t.minimum_sample_count = tighter(
            o.get("minimum_sample_count").and_then(Value::as_f64),
            t.minimum_sample_count as f64,
            false,
        ) as i64;
    }
    t
}

/// Closes one window: aggregate, evaluate, record the decision, and act on it. Idempotent.
pub async fn close_window(
    pool: &PgPool,
    due: &DueWindow,
    cfg: CloseConfig,
    now: DateTime<Utc>,
) -> RepoResult<CloseOutcome> {
    let scope = OrganizationScope::new(due.organization_id);
    let mut tx = begin(pool, scope).await?;

    let stage = crate::q(
        "SELECT s.status, s.window_started_at, s.window_closes_at, s.window_seconds, s.threshold_overrides, s.percentage \
         FROM rollout_stages s WHERE s.id = $1 FOR UPDATE",
    )
    .bind(due.stage_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(RepoError::NotFound)?;
    let status: String = stage.get("status");
    let started: Option<DateTime<Utc>> = stage.get("window_started_at");
    let closes: Option<DateTime<Utc>> = stage.get("window_closes_at");
    let (Some(started), Some(closes)) = (started, closes) else {
        return Ok(CloseOutcome::Skipped);
    };
    if status != "active" || closes > now || started != due.window_started_at {
        return Ok(CloseOutcome::Skipped);
    }

    let rel = crate::q(
        "SELECT r.status, r.policy_snapshot, r.policy_snapshot_hash, r.window_seconds, r.project_id, r.created_by, \
                nullif(p.settings->>'business_metric','') AS business_metric \
         FROM releases r JOIN projects p ON p.id = r.project_id WHERE r.id = $1 FOR UPDATE OF r",
    )
    .bind(due.release_id)
    .fetch_one(&mut *tx)
    .await?;
    let release_status: String = rel.get("status");
    let policy: PolicySnapshot = serde_json::from_value(rel.get::<Value, _>("policy_snapshot"))
        .map_err(|_| RepoError::Precondition("release.policy_snapshot_invalid"))?;
    let policy_hash: String = rel.get("policy_snapshot_hash");
    let project_id: Uuid = rel.get("project_id");
    let business_metric: Option<String> = rel.get("business_metric");
    let length_s: i32 = stage
        .get::<Option<i32>, _>("window_seconds")
        .unwrap_or_else(|| rel.get("window_seconds"));
    let overrides: Option<Value> = stage.get("threshold_overrides");
    let pct: i16 = stage.get("percentage");

    // Evidence: events attributed to the release inside [window start, window end).
    let ev_rows = crate::q(
        "SELECT event_type, success, latency_ms, variant, identity_hash, source FROM telemetry_events \
         WHERE organization_id = $1 AND release_id = $2 AND occurred_at >= $3 AND occurred_at < $4",
    )
    .bind(scope.id())
    .bind(due.release_id)
    .bind(started)
    .bind(closes)
    .fetch_all(&mut *tx)
    .await?;
    let samples: Vec<EventSample> = ev_rows
        .iter()
        .map(|r| EventSample {
            event_type: r.get("event_type"),
            success: r.get("success"),
            latency_ms: r.get("latency_ms"),
            variant: match r.get::<Option<String>, _>("variant").as_deref() {
                Some("control") => Variant::Control,
                Some("treatment") => Variant::Treatment,
                _ => Variant::None,
            },
            identity_hash: r.get("identity_hash"),
            synthetic: r.get::<String, _>("source") == "synthetic",
        })
        .collect();
    let metrics = compute_window(&samples, business_metric.as_deref());
    let thresholds = thresholds_for(&policy, overrides.as_ref(), true);
    let protected = [
        "payment_failure_rate",
        "error_rate",
        "p95_latency",
        "sample_sufficiency",
    ]
    .map(String::from);
    let stale = (now - closes) > Duration::seconds(2 * i64::from(length_s));
    let decision = evaluate(
        &metrics,
        &thresholds,
        &EvaluationContext {
            production: cfg.production,
            stale,
            require_fresh_evidence: true,
            policy_snapshot_hash: &policy_hash,
            protected_checks: &protected,
        },
    );

    let window_id = Uuid::now_v7();
    let inserted = crate::q(
        "INSERT INTO telemetry_windows (id, organization_id, release_id, stage_id, window_start, window_end, count_total, count_success, \
         treatment_count, control_count, error_rate, payment_failure_rate, p50_latency_ms, p95_latency_ms, p99_latency_ms, unique_identities, \
         sufficient, decision, source) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11::float8::numeric,$12::float8::numeric,$13,$14,$15,$16,$17,$18,$19) \
         ON CONFLICT (release_id, stage_id, window_start) DO NOTHING",
    )
    .bind(window_id)
    .bind(scope.id())
    .bind(due.release_id)
    .bind(due.stage_id)
    .bind(started)
    .bind(closes)
    .bind(metrics.count_total as i32)
    .bind(metrics.count_success as i32)
    .bind(metrics.treatment_count as i32)
    .bind(metrics.control_count as i32)
    .bind(metrics.error_rate)
    .bind(metrics.payment_failure_rate)
    .bind(metrics.p50_latency_ms)
    .bind(metrics.p95_latency_ms)
    .bind(metrics.p99_latency_ms)
    .bind(metrics.unique_identities as i32)
    .bind(metrics.count_total >= thresholds.minimum_sample_count)
    .bind(decision.result.as_str())
    .bind(metrics.source.as_str())
    .execute(&mut *tx)
    .await?;
    if inserted.rows_affected() == 0 {
        return Ok(CloseOutcome::Skipped);
    }

    let decision_id = Uuid::now_v7();
    crate::q(
        "INSERT INTO release_decisions (id, organization_id, release_id, stage_id, window_start, window_end, result, checks, sample_count, \
         sufficient, policy_snapshot_hash, telemetry_source, evaluator_version, inputs_hash, reason) \
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15) ON CONFLICT DO NOTHING",
    )
    .bind(decision_id)
    .bind(scope.id())
    .bind(due.release_id)
    .bind(due.stage_id)
    .bind(started)
    .bind(closes)
    .bind(decision.result.as_str())
    .bind(json!(decision.checks))
    .bind(metrics.count_total as i32)
    .bind(metrics.count_total >= thresholds.minimum_sample_count)
    .bind(&policy_hash)
    .bind(metrics.source.as_str())
    .bind(decision.evaluator_version)
    .bind(&decision.inputs_hash)
    .bind(decision.reason)
    .execute(&mut *tx)
    .await?;

    // Contiguous windows: the next one starts exactly where this one ended.
    crate::q(
        "UPDATE rollout_stages SET window_started_at = $2, window_closes_at = $3 WHERE id = $1",
    )
    .bind(due.stage_id)
    .bind(closes)
    .bind(closes + Duration::seconds(i64::from(length_s)))
    .execute(&mut *tx)
    .await?;

    let corr = Uuid::now_v7();
    write_audit(
        &mut tx,
        scope.id(),
        AuditEntry {
            actor: &SYSTEM,
            action: "decision.created",
            subject_type: "decision",
            subject_id: Some(decision_id),
            release_id: Some(due.release_id),
            before: None,
            after: Some(json!({ "result": decision.result.as_str(), "reason": decision.reason, "samples": metrics.count_total, "source": metrics.source.as_str(), "inputs_hash": decision.inputs_hash })),
            correlation_id: corr,
        },
    )
    .await?;
    enqueue_outbox(
        &mut tx,
        scope.id(),
        OutboxEvent {
            event_type: "telemetry.window.completed",
            aggregate_type: "release",
            aggregate_id: due.release_id,
            payload: json!({ "release_id": due.release_id, "stage_id": due.stage_id, "decision": decision.result.as_str(), "reason": decision.reason }),
            correlation_id: corr,
        },
    )
    .await?;

    // Act on the decision only while the release is actually running.
    let mut action = "recorded";
    if release_status == "running" {
        match decision.result {
            policy_engine::Outcome::Block => {
                apply_command_tx(
                    &mut tx,
                    scope,
                    due.release_id,
                    Command::GuardrailBlock,
                    &SYSTEM,
                    Some(decision.reason),
                )
                .await?;
                let failed = decision.checks.iter().find(|c| c.passed == Some(false));
                crate::q(
                    "INSERT INTO incidents (id, organization_id, project_id, release_id, title, severity, trigger, trigger_check, observed_value, \
                     threshold_value, exposure_at_trigger, summary) VALUES ($1,$2,$3,$4,$5,'major','guardrail_block',$6,$7::float8::numeric,$8::float8::numeric,$9,$10) ON CONFLICT DO NOTHING",
                )
                .bind(Uuid::now_v7())
                .bind(scope.id())
                .bind(project_id)
                .bind(due.release_id)
                .bind(format!("Guardrail blocked stage {pct}%"))
                .bind(failed.map(|c| c.name))
                .bind(failed.and_then(|c| c.observed))
                .bind(failed.map(|c| c.threshold))
                .bind(pct)
                .bind(format!("{} checks failed at {}% exposure. Inputs {}.", decision.checks.iter().filter(|c| c.passed == Some(false)).count(), pct, decision.inputs_hash))
                .execute(&mut *tx)
                .await?;
                action = "paused";
            }
            policy_engine::Outcome::Pass => {
                let next = crate::q("SELECT id, percentage FROM rollout_stages WHERE release_id = $1 AND status = 'pending' ORDER BY position LIMIT 1")
                    .bind(due.release_id)
                    .fetch_optional(&mut *tx)
                    .await?;
                if let Some(next) = next {
                    if policy.auto_advance && !policy.approval_required_for_every_stage {
                        // Hysteresis (ADR-021): auto-advance needs PASS_STREAK_REQUIRED consecutive passing windows for this
                        // stage. Any block or unknown window in between resets the streak.
                        let streak = pass_streak(&mut tx, due.release_id, due.stage_id).await?;
                        if streak < PASS_STREAK_REQUIRED {
                            action = "pass_streak_building";
                        } else {
                            // Auto-advance: the current stage is only `active` because its provider read-back matched, and this pass
                            // decision is fresh. The orchestrator still verifies the next stage before it becomes active.
                            let next_id: Uuid = next.get("id");
                            crate::q(
                                "UPDATE rollout_stages SET status = 'authorized' WHERE id = $1",
                            )
                            .bind(next_id)
                            .execute(&mut *tx)
                            .await?;
                            crate::q("UPDATE releases SET target_percentage = $2, version = version + 1 WHERE id = $1")
                            .bind(due.release_id)
                            .bind(next.get::<i16, _>("percentage"))
                            .execute(&mut *tx)
                            .await?;
                            write_audit(
                            &mut tx,
                            scope.id(),
                            AuditEntry {
                                actor: &SYSTEM,
                                action: "stage.authorized",
                                subject_type: "stage",
                                subject_id: Some(next_id),
                                release_id: Some(due.release_id),
                                before: Some(json!({ "status": "pending" })),
                                after: Some(
                                    json!({ "status": "authorized", "decision_id": decision_id }),
                                ),
                                correlation_id: corr,
                            },
                        )
                        .await?;
                            enqueue_outbox(
                            &mut tx,
                            scope.id(),
                            OutboxEvent {
                                event_type: "rollout.stage.authorized",
                                aggregate_type: "release",
                                aggregate_id: due.release_id,
                                payload: json!({ "release_id": due.release_id, "stage_id": next_id }),
                                correlation_id: corr,
                            },
                        )
                        .await?;
                            action = "auto_advanced";
                        }
                    } else {
                        request_stage_approval_tx(&mut tx, scope, due.release_id, now).await?;
                        action = "approval_requested";
                    }
                }
            }
            policy_engine::Outcome::Unknown => {}
        }
    }
    tx.commit().await?;
    let _ = rel.get::<Option<Uuid>, _>("created_by");
    Ok(CloseOutcome::Closed {
        result: decision.result.as_str().to_string(),
        reason: decision.reason.to_string(),
        action,
    })
}

/// Evidence source check used by the API: windows are labelled, and production decisions ignore anything but `application`.
pub fn source_label(s: Source) -> &'static str {
    s.as_str()
}

/// Length of the run of `pass` decisions ending at the most recent window of this stage.
async fn pass_streak(
    tx: &mut crate::tenant::Tx,
    release_id: Uuid,
    stage_id: Uuid,
) -> RepoResult<usize> {
    let rows = crate::q("SELECT result FROM release_decisions WHERE release_id = $1 AND stage_id = $2 ORDER BY window_end DESC LIMIT 10")
        .bind(release_id)
        .bind(stage_id)
        .fetch_all(&mut **tx)
        .await?;
    Ok(rows
        .iter()
        .take_while(|r| r.get::<String, _>("result") == "pass")
        .count())
}

/// Keys for a project (never the secret or its hash). Revoked keys stay listed for audit.
pub async fn list_api_keys(
    pool: &PgPool,
    scope: OrganizationScope,
    actor: &Actor,
    project_id: Uuid,
) -> RepoResult<Vec<Value>> {
    if let Actor::User { role, .. } = actor {
        if !role.can(domain::Permission::ApikeyManage) {
            return Err(RepoError::Forbidden("apikey:manage"));
        }
    }
    let mut tx = begin(pool, scope).await?;
    crate::q("SELECT 1 FROM projects WHERE id = $1 AND deleted_at IS NULL")
        .bind(project_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(RepoError::NotFound)?;
    let rows = crate::q(
        "SELECT to_jsonb(k) AS j FROM (SELECT id, project_id, name, prefix, scopes, created_at, last_used_at, revoked_at FROM api_keys WHERE project_id = $1 ORDER BY created_at DESC) k",
    )
    .bind(project_id)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(rows.into_iter().map(|r| r.get("j")).collect())
}

/// Revokes a key. Takes effect on the very next ingest request because every request re-checks the database.
pub async fn revoke_api_key(
    pool: &PgPool,
    scope: OrganizationScope,
    actor: &Actor,
    project_id: Uuid,
    key_id: Uuid,
) -> RepoResult<bool> {
    let revoked_by = match actor {
        Actor::User { id, role } => {
            if !role.can(domain::Permission::ApikeyManage) {
                return Err(RepoError::Forbidden("apikey:manage"));
            }
            Some(*id)
        }
        Actor::System { .. } => None,
    };
    let mut tx = begin(pool, scope).await?;
    let row = crate::q(
        "SELECT prefix, revoked_at FROM api_keys WHERE id = $1 AND project_id = $2 FOR UPDATE",
    )
    .bind(key_id)
    .bind(project_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(RepoError::NotFound)?;
    if row.get::<Option<DateTime<Utc>>, _>("revoked_at").is_some() {
        tx.commit().await?;
        return Ok(false);
    }
    crate::q("UPDATE api_keys SET revoked_at = now(), revoked_by = $2 WHERE id = $1")
        .bind(key_id)
        .bind(revoked_by)
        .execute(&mut *tx)
        .await?;
    write_audit(
        &mut tx,
        scope.id(),
        AuditEntry {
            actor,
            action: "apikey.revoked",
            subject_type: "apikey",
            subject_id: Some(key_id),
            release_id: None,
            before: Some(json!({ "prefix": row.get::<String, _>("prefix") })),
            after: Some(json!({ "revoked": true })),
            correlation_id: Uuid::now_v7(),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(true)
}
