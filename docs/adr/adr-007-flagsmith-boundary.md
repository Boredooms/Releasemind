# ADR-007: Flagsmith is the system of record for flag state

## Status

Accepted — 2026-11-28.

## Context

ReleaseMind orchestrates progressive delivery by changing feature-flag exposure. It could own flag evaluation (a shadow store) or delegate entirely to the flag provider.

## Decision

Flagsmith owns flag state and evaluation. ReleaseMind owns intent, policy, approvals, verification records and evidence. Every write is followed by a read-back verification; ReleaseMind never assumes its write succeeded and never stores a competing copy of flag state.

## Rationale

- No dual-write consistency problem.
- Two systems claiming truth is the classic drift source.
- Verification makes the boundary auditable: we can prove what the provider reports.
- Customers keep their existing flag tooling and evaluation paths.

## Consequences

| Positive | Negative |
| --- | --- |
| No shadow-store divergence | provider outage blocks application |
| Verification-based trust | extra read per operation (latency, rate limits) |
| Clear ownership | cannot support a provider without a management API |

Mitigations: circuit breaker, explicit `unreachable` states, pause rather than guess, drift detection.

Rejected: shadow flag store (consistency + trust problem), direct SDK evaluation from ReleaseMind (removes customer control).

## Related

- [flagsmith-verification](../07-integrations/flagsmith-verification.md)
- [flagsmith-drift-detection](../07-integrations/flagsmith-drift-detection.md)
