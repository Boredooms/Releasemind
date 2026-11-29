# Source-of-Truth Policy

## Purpose

State unambiguously which system owns which fact, so that services never duplicate, contradict or overwrite authoritative state.

## Scope

Ownership of every material fact in the platform, plus the rules for caching and mirroring.

## Ownership matrix

| Fact | Owner | ReleaseMind role | Contradiction resolution |
| --- | --- | --- | --- |
| Feature enabled state, segment rules, identity overrides | Flagsmith | Reads, writes through Management API, verifies by read-back | Flagsmith wins. ReleaseMind records the divergence as drift. |
| User identity, session, OAuth | Clerk | Verifies JWT via JWKS, maps `sub` to local user | Clerk wins for identity. ReleaseMind wins for permissions. |
| Organisation membership identity | Clerk (as claim) | Persists `memberships`, assigns roles | Local row wins after first provisioning; mismatch raises an auth error. |
| Role and permission grants | ReleaseMind (`memberships.role`) | Authoritative | ReleaseMind wins. Clerk roles are advisory only. |
| Release lifecycle state | ReleaseMind (`releases.status`) | Authoritative | ReleaseMind wins; external state is reconciled into it. |
| Approval validity | ReleaseMind (`approvals`) | Authoritative | ReleaseMind wins. |
| Telemetry events | ReleaseMind (`telemetry_events`) | Authoritative store | Ingested once per `event_id`. |
| Aggregated metrics | ReleaseMind (`telemetry_windows`) | Authoritative derived data | Recomputed from events; never hand-edited. |
| Repository content, PRs, commits | GitHub | Mirrors metadata into `release_changes` | GitHub wins. |
| Email delivery status | Resend | Records send attempts | Resend wins for delivery outcome. |
| Traces, logs, uptime | Better Stack / OTel backend | Emits, does not own | Provider wins for telemetry of the platform itself. |
| Secrets | Deployment platform secret store | Reads at boot | Provider secret store wins. |

## Rules

1. **No shadow authority.** A service MUST NOT keep a mutable copy of a fact it does not own, other than a cache with a stated TTL and invalidation trigger.
2. **Cache TTLs.** Flagsmith reads: 30 s in-process, 300 s Redis. Membership claims: request-scoped only. Project metadata: 60 s.
3. **Write-then-verify.** Any external write is followed by a read-back before ReleaseMind records `applied`. See [flagsmith-verification](../07-integrations/flagsmith-verification.md).
4. **Desired vs observed.** ReleaseMind persists `desired_state` (what policy says) and `observed_state` (last verified read). Divergence is a first-class `integration_drift` record.
5. **Conflicting updates.** If Flagsmith reports a state that ReleaseMind did not write and no operator action exists in `audit_logs`, the orchestrator pauses the affected stage and raises `drift.detected`.

## Diagram

```mermaid
flowchart LR
  G[GitHub] -->|webhooks| R[ReleaseMind]
  C[Clerk] -->|JWT| R
  R -->|desired state| F[Flagsmith]
  F -->|observed state| R
  R -->|email| RS[Resend]
  R -->|traces/metrics| BS[Better Stack]
  P[(PostgreSQL)] --- R
  RD[(Redis cache)] --- R
```

## Dependencies

[glossary](glossary.md), [tenant-isolation](../02-architecture/tenant-isolation.md).

## Acceptance criteria

- No table stores a mutable copy of Flagsmith feature state beyond `observed_state` snapshots with timestamps.
- Every external write path has a corresponding verification step documented.
- Drift detection is implemented for all Flagsmith-mapped fields listed in [flagsmith-drift-detection](../07-integrations/flagsmith-drift-detection.md).

## Related documents

- [architecture-principles](../02-architecture/architecture-principles.md)
- [flagsmith-verification](../07-integrations/flagsmith-verification.md)
- [tenant-isolation](../02-architecture/tenant-isolation.md)
