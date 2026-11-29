# Flagsmith Integration

## Purpose

Define exactly what ReleaseMind does with Flagsmith, what it must never do, and how the boundary is enforced.

## Scope

Integration boundary and adapter design. Provider endpoints in [flagsmith-management-api](flagsmith-management-api.md); evaluation in [flagsmith-evaluation](flagsmith-evaluation.md).

## What Flagsmith provides

- Feature definitions with per-environment states.
- Segments with conditions and percentage splits.
- Identity overrides.
- SDK and edge evaluation for application code.
- A Management API for administrative operations.

Official documentation: <https://docs.flagsmith.com>

## What ReleaseMind owns

| Concern | Owner |
| --- | --- |
| Which feature a release targets | ReleaseMind |
| Rollout ladder and stage order | ReleaseMind |
| When a stage may advance | ReleaseMind |
| Who may approve | ReleaseMind |
| Whether telemetry passes guardrails | ReleaseMind |
| The actual flag value at request time | Flagsmith |
| Segment membership for a given identity | Flagsmith |
| Identity override precedence | Flagsmith |

## Hard rules

1. **No local flag evaluation.** ReleaseMind never decides flag values for customer applications. Only `observed_state` snapshots and probe results are stored.
2. **No shadow store.** There is no table of feature flags as a source of truth; only references (`feature_key`, `segment_key`) and observed snapshots.
3. **No exposure change outside the orchestrator.** Only `release-orchestrator` issues writes.
4. **Segment-scoped writes for progressive stages.** The environment default is left disabled until the terminal stage, and even then only if `promote_to_environment_default` is enabled.
5. **Verify every write.** A write is recorded applied only after read-back matches ([flagsmith-verification](flagsmith-verification.md)).
6. **Token never leaves the server.** No browser call, no log line, no error body.

## Adapter surface

```text
crates/integrations/flagsmith/
  client.rs        HTTP, auth, retry, breaker, tracing
  projects.rs      list/read projects
  environments.rs  resolve environment by name/key
  features.rs      read feature states per environment
  segments.rs      read/update segments, percentage split
  targeting.rs     preserve conditions, replace split
  evaluation.rs    identity probes via edge/API
  verification.rs  desired vs observed comparison
```

## Configuration

| Variable | Purpose |
| --- | --- |
| `FLAGSMITH_API_URL` | Management API base (e.g. `https://api.flagsmith.com/api/v1`) |
| `FLAGSMITH_ORGANIZATION_TOKEN` | server-side token for management operations (fallback if no per-integration token) |
| `FLAGSMITH_EDGE_URL` | evaluation base (e.g. `https://edge.api.flagsmith.com/api/v1`) |

Per-integration tokens (stored encrypted) take precedence over the environment fallback. The fallback exists for the demo project only and must be removed before multi-customer use — recorded as a technical-debt item.

## Connection flow

```mermaid
sequenceDiagram
  participant A as Admin
  participant CP as Control Plane
  participant FS as Flagsmith
  A->>CP: POST /integrations/flagsmith { token, environment }
  CP->>FS: list projects
  FS-->>CP: projects
  CP->>FS: read environment
  FS-->>CP: environment metadata
  CP->>CP: encrypt token (AAD = integration id)
  CP-->>A: 201 masked metadata
```

## Behaviour on provider anomalies

| Anomaly | Response |
| --- | --- |
| Token lacks permission for a project | `integration.invalid_credentials`, no partial save |
| Segment renamed externally | reconciliation reports `segment_deleted` and pauses releases |
| Feature disabled externally | drift `feature_disabled`, pause + alert |
| Unexpected percentage | drift `exposure_changed`, pause |
| API version change | contract test fails in CI before deploy |

## Environments

Flagsmith environments map 1:1 to ReleaseMind project environments. Mapping is explicit and stored (`external_environment`), never inferred from naming. Cross-environment writes are refused: a release bound to `production` cannot address a `staging` environment key.

## Testing

| Test | Type |
| --- | --- |
| Token validation with invalid token | integration (live, staging project) |
| Segment read mapping | contract fixture |
| Percentage update + read-back | live staging project, dedicated segment |
| Evaluation probe true/false split | live staging environment |
| Drift detection on manual change | live staging, revert afterwards |

Live tests use a dedicated Flagsmith project named `ReleaseMind CI`, never a customer project, and are skipped in forks without credentials.

## Limits and plan notes

> **UNVERIFIED:** request quotas, segment limits and feature limits differ by Flagsmith plan. Confirm current limits at <https://www.flagsmith.com/pricing> before sizing. ReleaseMind assumes it may be rate limited and handles 429 with backoff.

## Dependencies

[flagsmith-management-api](flagsmith-management-api.md).

## Acceptance criteria

- No code path outside the orchestrator issues a provider write (lint + test).
- Every write has a verification record.
- Token never appears in responses, logs, traces or error bodies.

## Related documents

- [ADR-007](../adr/adr-007-flagsmith-boundary.md)
- [flagsmith-rollout](flagsmith-rollout.md)
