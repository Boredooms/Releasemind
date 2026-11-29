# Failure Runbooks

## Purpose

Provide a concrete procedure for every failure class the alerts reference.

## Scope

Operational failures. Anchors here are linked from [alerting](../09-observability/alerting.md) and product docs.

## Format

Each runbook: symptom → confirm → contain → resolve → verify → follow-up.

## Service down

Anchor: `#service-down` (alert A1/A11)

1. Confirm externally: `curl -s -o /dev/null -w "%{http_code}" <url>/health/ready`.
2. Check Render events for restarts/OOM.
3. Check the last deploy; if it precedes the failure, roll back ([deployment-rollback](../12-deployment/deployment-rollback.md)).
4. If DB-related, check Supabase status and connection count.
5. Verify: ready 200, `/api/v1/system-status` ok, one authenticated request.
6. Post an incident note; if customers affected, use the SEV comms template.

## Outbox lag

Anchor: `#outbox-lag` (A3)

1. Read `outbox_lag_seconds` and the oldest unprocessed row.
2. Is the orchestrator running? Check heartbeat and "relay leader acquired" log.
3. If leader missing: verify the advisory lock is not held by a zombie session (`pg_locks`), then restart the worker.
4. If failures repeat: inspect `last_error` classification; permanent errors move to dead letter, retryable ones back off.
5. **Do not** mark events processed manually: that loses a provider write.
6. Verify lag < 5 s and a test command completes.

## Verification failure

Anchor: `#verification-failure` (A4)

1. Identify the release and stage from the log/metric.
2. Compare requested vs observed split (drift detail).
3. If drift: pause the release (product), investigate who/what changed the provider.
4. If a provider bug: keep the release paused; never force-verify.
5. Verify: next window produces a decision with a truthful state.
6. Follow-up: incident + autopsy note.

## Provider outage

Anchor: `#provider-outage` (A5)

1. Check Flagsmith status page and our error rate by operation.
2. Confirm breakers are open (so we stop hammering).
3. Releases pause automatically; tell affected customers in product terms.
4. Do not retry manually in a loop; wait for recovery and let backoff resume.
5. On recovery: verify one release end to end, then resume others.

## Telemetry delay

Anchor: `#telemetry-delay` (A6)

1. Check `window_close_lag_seconds` and closer logs.
2. If the closer is stuck: restart telemetry-engine (leader lock re-acquired).
3. If ingest is slow: check DB latency and pool saturation.
4. Verify: a window closes within one interval and decisions appear.
5. Note: delayed evidence means decisions use `unknown`, not stale `pass`.

## Drift

Anchor: `#drift` (A7)

1. Open the release's drift panel; read the classification.
2. `exposure_changed` / `feature_disabled` / `segment_deleted` → release is paused; contact the owner.
3. Never auto-restore. The human decides: re-apply previous state or accept the change and end the release.
4. Verify with a fresh provider read.

## Database pressure

Anchor: `#database-pressure` (A8)

1. Check `pg_stat_activity` for long-running queries and pool usage.
2. Kill only our own runaway queries after capturing the SQL.
3. Check for a missing index on a new query pattern.
4. Verify pool < 60 % and p95 stable.

## Redis degraded

Anchor: `#redis-degraded` (A9)

1. Confirm Upstash status and TLS connectivity.
2. Expect limiter fallback (2× limits) — verify it is active, not silently failing open.
3. No correctness impact: Redis holds no authoritative state.
4. Verify `redis_fallback_active` returns to 0.

## Dead letter

Anchor: `#dead-letter` (A10)

1. Inspect the dead-lettered integration event and its error class.
2. Fix the cause (credential, mapping, provider limit).
3. Requeue via the admin action; it is audited.
4. Verify the corresponding operation reaches a terminal state.

## Worker stalled

Anchor: `#worker-stalled` (A12)

1. Check heartbeat; restart the worker if missed 3×.
2. On restart, confirm overdue jobs run (approval expiry first).
3. Verify expired approvals are now `expired` and no advance used one.

## Rollback failure

Anchor: `#rollback-failure`

1. Confirm the rollback's current operation state and provider observed split.
2. If the provider write succeeded but verification failed → treat as drift: set the release to `paused`, do not retry blindly.
3. If the write failed permanently → the release stays at the earlier percentage; record the discrepancy and inform the owner.
4. If the provider is unreachable → wait for recovery; the operation resumes from the outbox with the same `operation_key`, so no duplicate exposure change occurs.
5. If the feature cannot be re-exposed safely → use the kill switch ([kill-switch-workflow](../08-release-management/kill-switch-workflow.md)) and document the manual provider action.
6. Verify: provider observed split equals the intended rollback target, audit shows `release.rollback_started` and either `release.rolled_back` or a failure with reason.
7. Follow-up: incident note, autopsy gap entry, and a regression test if the failure was logical.

## Acceptance criteria

- Every alert ID maps to a runbook section here.
- Each runbook has a verification step.
- Runbooks rehearsed at least once for the P1 set.

## Related documents

- [monitoring-runbooks](monitoring-runbooks.md)
- [incident-management](incident-management.md)
