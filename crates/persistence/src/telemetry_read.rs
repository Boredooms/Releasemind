//! Read models over windows and decisions, and the deterministic synthetic generator.
//!
//! Reads never turn an unknown into a number: absent metrics are JSON null, `unknown` decisions carry their
//! reason, and a window with no events is returned as a visible gap rather than omitted or zero-filled.

use crate::error::{RepoError, RepoResult};
use crate::telemetry::{ingest, ApiKeyAuth, IncomingEvent, IngestResult};
use crate::tenant::{begin, begin_unscoped};
use chrono::{DateTime, Duration, Utc};
use domain::OrganizationScope;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Row};
use uuid::Uuid;

/// `range`: `stage` (current stage only), `30m`, `1h`, `6h` or `all`.
pub async fn release_telemetry(
    pool: &PgPool,
    scope: OrganizationScope,
    release_id: Uuid,
    range: &str,
    now: DateTime<Utc>,
) -> RepoResult<Value> {
    let since = match range {
        "30m" => Some(now - Duration::minutes(30)),
        "1h" => Some(now - Duration::hours(1)),
        "6h" => Some(now - Duration::hours(6)),
        "stage" | "all" => None,
        _ => {
            return Err(RepoError::Validation(
                "validation.failed: range must be stage, 30m, 1h, 6h or all".into(),
            ))
        }
    };
    let mut tx = begin(pool, scope).await?;
    let rel = crate::q("SELECT current_stage_id, policy_snapshot, window_seconds FROM releases WHERE id = $1 AND deleted_at IS NULL")
        .bind(release_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(RepoError::NotFound)?;
    let stage: Option<Uuid> = rel.get("current_stage_id");
    let policy: Value = rel.get("policy_snapshot");
    let only_stage = if range == "stage" { stage } else { None };
    let rows = crate::q(
        "SELECT w.stage_id, w.window_start, w.window_end, w.count_total, w.count_success, w.treatment_count, w.control_count, \
                w.error_rate::float8 AS error_rate, w.payment_failure_rate::float8 AS payment_failure_rate, w.p50_latency_ms, w.p95_latency_ms, w.p99_latency_ms, \
                w.unique_identities, w.sufficient, w.decision, w.source, d.reason, d.checks \
         FROM telemetry_windows w \
         LEFT JOIN release_decisions d ON d.release_id = w.release_id AND d.stage_id = w.stage_id AND d.window_start = w.window_start \
         WHERE w.release_id = $1 AND ($2::uuid IS NULL OR w.stage_id = $2) AND ($3::timestamptz IS NULL OR w.window_end >= $3) \
         ORDER BY w.window_start LIMIT 500",
    )
    .bind(release_id)
    .bind(only_stage)
    .bind(since)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    let windows: Vec<Value> = rows
        .iter()
        .map(|r| {
            let decision: Option<String> = r.get("decision");
            json!({
                "stage_id": r.get::<Uuid, _>("stage_id"),
                "window_start": r.get::<DateTime<Utc>, _>("window_start"),
                "window_end": r.get::<DateTime<Utc>, _>("window_end"),
                "count_total": r.get::<i32, _>("count_total"),
                "count_success": r.get::<i32, _>("count_success"),
                "error_rate": r.get::<Option<f64>, _>("error_rate"),
                "payment_failure_rate": r.get::<Option<f64>, _>("payment_failure_rate"),
                "p50_latency_ms": r.get::<Option<i32>, _>("p50_latency_ms"),
                "p95_latency_ms": r.get::<Option<i32>, _>("p95_latency_ms"),
                "p99_latency_ms": r.get::<Option<i32>, _>("p99_latency_ms"),
                "treatment_count": r.get::<i32, _>("treatment_count"),
                "control_count": r.get::<i32, _>("control_count"),
                "unique_identities": r.get::<Option<i32>, _>("unique_identities"),
                "sufficient": r.get::<bool, _>("sufficient"),
                "decision": decision,
                "unknown": decision.as_deref() == Some("unknown"),
                "reason": r.get::<Option<String>, _>("reason"),
                "source": r.get::<String, _>("source"),
                "checks": r.get::<Option<Value>, _>("checks"),
            })
        })
        .collect();
    Ok(json!({
        "release_id": release_id,
        "stage_id": stage,
        "range": range,
        "attribution": "release",
        "window_seconds": rel.get::<i32, _>("window_seconds"),
        "windows": windows,
        "thresholds": {
            "max_payment_failure_rate": policy.get("max_payment_failure_rate"),
            "max_error_rate": policy.get("max_error_rate"),
            "max_p95_latency_ms": policy.get("max_p95_latency_ms"),
            "minimum_sample_count": policy.get("minimum_sample_count"),
        },
        "next_cursor": null,
    }))
}

/// `healthy` (latest decision passed), `critical` (blocked), `unknown` (no sufficient window, or the latest window is unknown).
pub async fn release_health(
    pool: &PgPool,
    scope: OrganizationScope,
    release_id: Uuid,
    now: DateTime<Utc>,
) -> RepoResult<Value> {
    let mut tx = begin(pool, scope).await?;
    let rel = crate::q(
        "SELECT r.current_stage_id, r.current_percentage, r.window_seconds, s.position FROM releases r LEFT JOIN rollout_stages s ON s.id = r.current_stage_id WHERE r.id = $1 AND r.deleted_at IS NULL",
    )
    .bind(release_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(RepoError::NotFound)?;
    let stage: Option<Uuid> = rel.get("current_stage_id");
    let window_seconds: i32 = rel.get("window_seconds");
    let last = match stage {
        Some(sid) => {
            crate::q("SELECT result, reason, checks, window_end, telemetry_source FROM release_decisions WHERE release_id = $1 AND stage_id = $2 ORDER BY window_end DESC LIMIT 1")
                .bind(release_id)
                .bind(sid)
                .fetch_optional(&mut *tx)
                .await?
        }
        None => None,
    };
    tx.commit().await?;
    let (health, passed, total, last_end, source, reason, stale) = match &last {
        None => (
            "unknown",
            0,
            0,
            None,
            None,
            Some("no_decision_yet".to_string()),
            false,
        ),
        Some(d) => {
            let checks: Value = d.get("checks");
            let arr = checks.as_array().cloned().unwrap_or_default();
            let passed = arr.iter().filter(|c| c["passed"] == json!(true)).count();
            let end: DateTime<Utc> = d.get("window_end");
            let stale = now - end > Duration::seconds(2 * i64::from(window_seconds));
            let result: String = d.get("result");
            let h = match (result.as_str(), stale) {
                (_, true) => "unknown",
                ("pass", _) => "healthy",
                ("block", _) => "critical",
                _ => "unknown",
            };
            (
                h,
                passed,
                arr.len(),
                Some(end),
                Some(d.get::<String, _>("telemetry_source")),
                d.get::<Option<String>, _>("reason"),
                stale,
            )
        }
    };
    Ok(json!({
        "release_id": release_id,
        "stage": rel.get::<Option<i16>, _>("position"),
        "exposure": rel.get::<Option<i16>, _>("current_percentage"),
        "health": health,
        "checks_passed": passed,
        "checks_total": total,
        "last_window_end": last_end,
        "stale": stale,
        "source": source,
        "reason": reason,
    }))
}

/// Cross-tenant counters for the health endpoint: no tenant data, only queue depth.
pub async fn outbox_stats(pool: &PgPool) -> RepoResult<Value> {
    let mut tx = begin_unscoped(pool).await?;
    let r = crate::q("SELECT pending, oldest_pending_seconds, dead_letters FROM outbox_stats()")
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(json!({
        "pending": r.get::<i64, _>("pending"),
        "oldest_pending_seconds": r.get::<Option<f64>, _>("oldest_pending_seconds").map(|s| s.round()),
        "dead_letters": r.get::<i64, _>("dead_letters"),
    }))
}

// ---------------------------------------------------------------- synthetic generator

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    /// 99.2 % success, 0.8 % failure, P95 280 ms, 1 000 samples.
    Healthy,
    /// 97.6 % success, 2.4 % failure, P95 620 ms, 1 000 samples.
    Regression,
}

impl Profile {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "healthy" => Some(Self::Healthy),
            "regression" => Some(Self::Regression),
            _ => None,
        }
    }
    fn failures(self) -> usize {
        match self {
            Self::Healthy => 8,
            Self::Regression => 24,
        }
    }
    fn p95(self) -> i64 {
        match self {
            Self::Healthy => 280,
            Self::Regression => 620,
        }
    }
}

const SAMPLES: usize = 1000;

/// Deterministic xorshift seeded from `(release_id, bucket)`; the same inputs always give the same stream.
struct Prng(u64);
impl Prng {
    fn seeded(release: Uuid, bucket: i64) -> Self {
        let h = Sha256::digest(format!("{release}|{bucket}").as_bytes());
        Self(u64::from_le_bytes(h[..8].try_into().unwrap_or([1; 8])) | 1)
    }
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
}

/// Builds the profile's 1 000 events. Failures are spread uniformly, 950 latencies sit at or below the target
/// (the 95th percentile equals the target exactly), the rest above it. Every event is labelled `synthetic`.
pub fn synthetic_events(release: Uuid, profile: Profile, now: DateTime<Utc>) -> Vec<IncomingEvent> {
    let bucket = now.timestamp() / 300;
    let mut rng = Prng::seeded(release, bucket);
    let target = profile.p95();
    let fail_every = SAMPLES / profile.failures();
    (0..SAMPLES)
        .map(|i| {
            let failed = i % fail_every == 0 && i / fail_every < profile.failures();
            let latency = if i < 950 {
                target - (rng.next() % 40) as i64 * if i == 0 { 0 } else { 1 }
            } else {
                target + 20 + (rng.next() % 200) as i64
            };
            let latency = if i == 0 { target } else { latency };
            let mut id =
                Sha256::digest(format!("{release}|{bucket}|{i}").as_bytes())[..16].to_vec();
            id[6] = (id[6] & 0x0f) | 0x70; // version 7 shaped, deterministic
            id[8] = (id[8] & 0x3f) | 0x80;
            IncomingEvent {
                event_id: Uuid::from_slice(&id).unwrap_or_else(|_| Uuid::nil()),
                event_type: if failed {
                    "payment.failed".into()
                } else {
                    "payment.completed".into()
                },
                release_id: Some(release),
                identity_id: Some(format!("synthetic_user_{}", i % 400)),
                variant: Some("treatment".into()),
                feature_key: None,
                latency_ms: Some(latency),
                success: !failed,
                occurred_at: now - Duration::seconds(60 + (i as i64 % 120)),
                source: Some("synthetic".into()),
                attributes: Some(json!({ "currency": "USD" })),
            }
        })
        .collect()
}

/// Sends the profile through the real ingest path (validation, attribution, dedupe). Never callable in production:
/// the control-plane route refuses unless `APP_ENV` is a local environment.
pub async fn generate(
    pool: &PgPool,
    auth: ApiKeyAuth,
    identity_salt: &str,
    release: Uuid,
    profile: Profile,
    now: DateTime<Utc>,
) -> RepoResult<IngestResult> {
    let events = synthetic_events(release, profile, now);
    let mut total = IngestResult::default();
    for chunk in events.chunks(500) {
        let r = ingest(pool, auth, identity_salt, chunk.to_vec(), now).await?;
        total.accepted += r.accepted;
        total.rejected += r.rejected;
        total.duplicates += r.duplicates;
        total.errors.extend(r.errors);
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use policy_engine::{compute_window, EventSample, Variant};

    fn samples(e: &[IncomingEvent]) -> Vec<EventSample> {
        e.iter()
            .map(|x| EventSample {
                event_type: x.event_type.clone(),
                success: x.success,
                latency_ms: x.latency_ms.map(|l| l as i32),
                variant: Variant::Treatment,
                identity_hash: None,
                synthetic: true,
            })
            .collect()
    }

    #[test]
    fn profiles_hit_the_documented_numbers_exactly() {
        let r = Uuid::now_v7();
        let now = Utc::now();
        let h = compute_window(
            &samples(&synthetic_events(r, Profile::Healthy, now)),
            Some("payment.failed"),
        );
        assert_eq!(
            (h.count_total, h.count_success, h.p95_latency_ms),
            (1000, 992, Some(280))
        );
        assert!(
            (h.error_rate.unwrap() - 0.8).abs() < 1e-9
                && (h.payment_failure_rate.unwrap() - 0.8).abs() < 1e-9
        );
        let g = compute_window(
            &samples(&synthetic_events(r, Profile::Regression, now)),
            Some("payment.failed"),
        );
        assert_eq!((g.count_success, g.p95_latency_ms), (976, Some(620)));
        assert!((g.error_rate.unwrap() - 2.4).abs() < 1e-9);
    }

    #[test]
    fn the_same_seed_gives_identical_events_and_every_event_is_labelled() {
        let r = Uuid::now_v7();
        let now = Utc::now();
        let a = synthetic_events(r, Profile::Healthy, now);
        let b = synthetic_events(r, Profile::Healthy, now);
        assert_eq!(
            a.iter()
                .map(|e| (e.event_id, e.latency_ms))
                .collect::<Vec<_>>(),
            b.iter()
                .map(|e| (e.event_id, e.latency_ms))
                .collect::<Vec<_>>()
        );
        assert!(a.iter().all(|e| e.source.as_deref() == Some("synthetic")));
        let ids: std::collections::HashSet<_> = a.iter().map(|e| e.event_id).collect();
        assert_eq!(ids.len(), 1000, "ids are unique");
        // failures are spread across the window, not clustered at the end
        let first_half = a[..500].iter().filter(|e| !e.success).count();
        assert!((3..=5).contains(&first_half), "{first_half}");
    }
}
