# ADR-020: AI-assisted analysis is advisory, never authoritative

## Status

Accepted — 2026-11-28. Applies to roadmap features; no AI feature ships in v1.

## Context

An AI layer could summarise autopsies, explain risk factors or suggest next steps. It could also hallucinate, leak data to a third party, or be trusted to make a change that affects production exposure.

## Decision

Any future AI capability:

1. Is **advisory only** — it may annotate a release, incident or autopsy with text; it may never advance, approve, roll back or modify a policy.
2. Runs server-side with an owner-provided key; keys never reach the browser.
3. Receives only data the requesting user can already see (same authorisation path).
4. Is visibly labelled as generated, with the model and timestamp.
5. Can be disabled per organisation; off by default.
6. Never receives provider credentials or personal data beyond what the user sees.
7. Has a deterministic fallback (the existing factual summary) when unavailable.

## Rationale

- Safety invariants must not depend on a probabilistic system.
- Data minimisation and authorisation consistency avoid a new leak surface.
- Labelling preserves trust and auditability.

## Consequences

| Positive | Negative |
| --- | --- |
| No safety dependency on a model | less "magic" automation |
| Clear UX expectations | requires a factual fallback |
| Bounded data exposure | opt-in reduces adoption |

Rejected: AI-driven auto-advance (unsafe and unexplainable), AI threshold tuning (violates ADR-017), client-side model calls (key exposure).

## Related

- [architecture-decisions](../02-architecture/architecture-decisions.md)
- [guardrail-engine](../08-release-management/guardrail-engine.md)
