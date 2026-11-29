# Event-Driven Architecture

## Purpose

Catalogue every internal event with producer, consumers, payload and effect, so that async behaviour is fully specified.

## Scope

Internal domain events (not OTel spans, not webhooks). Transport in [service-communication](service-communication.md).

## Event catalogue

| Event | Producer | Consumers | Effect |
| --- | --- | --- | --- |
| `organization.member.invited` | control-plane | maintenance-worker | send invitation email |
| `project.created` | control-plane | control-plane | seed default policy |
| `integration.connected` | control-plane | maintenance-worker | schedule validation check |
| `integration.deleted` | control-plane | orchestrator | pause releases using it |
| `release.created` | control-plane | orchestrator | initialise stage plan validation |
| `release.analysis.requested` | control-plane | ingress/orchestrator | fetch GitHub data, compute risk |
| `release.analysis.completed` | orchestrator | control-plane | update risk fields |
| `release.command.issued` | control-plane | orchestrator | execute start/advance/pause/rollback |
| `rollout.stage.authorized` | orchestrator | orchestrator | apply desired state |
| `rollout.stage.applying` | orchestrator | control-plane | UI hint |
| `flagsmith.override.updated` | orchestrator | control-plane | show operation record |
| `flagsmith.state.verified` | orchestrator | control-plane | mark stage active |
| `verification.failed` | orchestrator | control-plane, maintenance | pause + alert |
| `approval.requested` | control-plane | maintenance | email approvers |
| `approval.decided` | control-plane | orchestrator, maintenance | proceed or abort |
| `approval.expired` | maintenance | control-plane | UI state, request re-issue |
| `telemetry.batch.accepted` | telemetry-engine | telemetry-engine | window counters |
| `telemetry.window.completed` | telemetry-engine | orchestrator | evaluate guardrails |
| `guardrail.evaluated` | orchestrator | control-plane | decision record visible |
| `rollout.paused` | orchestrator | maintenance | notify, incident candidate |
| `rollout.advanced` | orchestrator | control-plane | timeline |
| `release.completed` | orchestrator | maintenance | completion email |
| `release.rolled_back` | orchestrator | control-plane | timeline |
| `drift.detected` | maintenance | orchestrator, control-plane | pause + banner |
| `drift.resolved` | maintenance | control-plane | clear banner |
| `incident.opened` / `incident.closed` | control-plane | maintenance | notify |
| `outbox.dead_lettered` | any | ops alert | manual intervention |

## Event → state transition map

```mermaid
flowchart LR
  CMD[release.command.issued advance] --> AUTH[rollout.stage.authorized]
  AUTH --> APPLY[write provider]
  APPLY --> UPD[flagsmith.override.updated]
  UPD --> VER{verify}
  VER -->|match| VOK[flagsmith.state.verified -> stage active]
  VER -->|mismatch| VFAIL[verification.failed -> pause]
  WIN[telemetry.window.completed] --> EVAL[guardrail.evaluated]
  EVAL -->|BLOCK| PAUSE[rollout.paused]
  EVAL -->|PASS| PROPOSE[approval.requested]
```

## Payload schemas (v1)

```json
// rollout.stage.authorized
{ "release_id": "...", "stage_id": "...", "from_percentage": 1, "to_percentage": 5,
  "approval_id": null, "policy_snapshot_hash": "sha256:..." }
```

```json
// telemetry.window.completed
{ "release_id": "...", "stage_id": "...", "window_start": "...", "window_end": "...",
  "sample_count": 1000, "exposed_count": 1000, "attribution": "identity",
  "metrics": { "payment_failure_rate": 0.8, "error_rate": 0.8, "p95_latency_ms": 280 },
  "source": "synthetic" }
```

```json
// guardrail.evaluated
{ "release_id": "...", "stage_id": "...", "decision": "pass",
  "checks": [ { "name": "payment_failure_rate", "observed": 0.8, "threshold": 1.5, "passed": true } ],
  "inputs_hash": "sha256:...", "evaluated_at": "..." }
```

## Consumer rules

1. Never trust payload state; re-read the aggregate.
2. Process aggregates serially (advisory lock).
3. Persist side effects and the next event in one transaction.
4. If a required precondition is no longer true, record `superseded` and stop — do not "fix" state.
5. Emit failure events rather than silently swallowing.

## Exactly-once *effect*

Achieved by dedupe keys plus idempotent provider operations, not by broker guarantees. Provider writes carry an `operation_key`; a duplicate command finds the existing `release_operations` row and returns its outcome.

## Dead letters

`outbox_dead_letters` stores event, error, attempts and stack summary. Ops runbook: [failure-runbooks](../14-operations/failure-runbooks.md).

## Dependencies

[transactional-outbox](transactional-outbox.md).

## Acceptance criteria

- Every event has a producer and at least one consumer or is declared observational.
- Contract tests validate each payload against the schemas above.
- Replaying a full outbox never changes the final state (idempotency test).

## Related documents

- [service-boundaries](service-boundaries.md)
- [telemetry-event-contract](../09-observability/telemetry-event-contract.md)
- [contract-testing](../11-testing/contract-testing.md)
