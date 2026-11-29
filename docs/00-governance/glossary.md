# Glossary

## Purpose

Explain domain and provider concepts to new contributors, and disambiguate terms that providers use differently from ReleaseMind.

## Scope

Concept definitions with short explanations. Identifier spellings are governed by [project-terminology](project-terminology.md).

## Provider vocabulary disambiguation

| Term | Flagsmith meaning | ReleaseMind meaning |
| --- | --- | --- |
| Environment | A deployment target inside a Flagsmith project (Development, Staging, Production) with its own API key | Mapped 1:1 to a ReleaseMind project environment; ReleaseMind stores the mapping, never the key in the browser |
| Feature | A flag definition with states per environment | A reference (`feature_key`) attached to a release |
| Feature state | Enabled/disabled + value in one environment | Read-only observed state, cached with TTL |
| Segment | A reusable set of targeting rules, optionally percentage-split | Canary targeting unit referenced by `flagsmith_segment` |
| Identity | An end user identified by `django_id` or `identifier` traits | Only used for evaluation probes and verification, not stored as customer data |
| Percentage split | A rule that assigns a deterministic subset of identities | The progressive-delivery mechanism ReleaseMind drives |
| Remote config | A JSON value attached to a feature state | Not used for control flow; MAY carry release metadata |

| Term | Clerk meaning | ReleaseMind meaning |
| --- | --- | --- |
| Organisation | Clerk's tenant object with members and roles | Mirrored locally as `organizations`; Clerk is identity source, ReleaseMind is authorisation source |
| Session | Short-lived auth token | Verified per request via JWKS; never trusted for authorisation alone |

| Term | Supabase meaning | ReleaseMind meaning |
| --- | --- | --- |
| Project | A hosted PostgreSQL instance plus optional platform features | Used **only** as managed PostgreSQL. Supabase Auth, Storage, Realtime and Edge Functions are out of scope. |

## Domain concepts

**Progressive delivery** — Increasing exposure of a change in ordered steps (1 → 5 → 10 → 25 → 50 → 100 %) gated by evidence and approval.

**Guardrail** — Deterministic threshold over an aggregated telemetry window, e.g. `payment_failure_rate <= 1.5`.

**Sample sufficiency** — A minimum count of attributed events required before any decision other than `UNKNOWN` is allowed.

**Attribution** — Binding an event to a release and exposure group. Without attribution, the event is application-wide and cannot justify a stage decision.

**Control vs treatment** — Exposed (treatment) and unexposed (control) cohorts of the same release window. Only comparable when identity exposure is stable.

**Kill switch** — Immediate disable path that bypasses rollout stages but still requires audit, reason and post-hoc reconciliation.

**Drift** — Divergence between the configuration ReleaseMind last verified and what Flagsmith currently reports.

**Autopsy** — Post-incident reconstruction joining release timeline, telemetry windows, decisions, approvals and external operations.

**Release Memory** — Historical release outcomes used for risk scoring priors and operator context. Memory informs; it never authorises.

**Synthetic telemetry** — Generated events used for demonstration and testing. Always labelled `source=synthetic`, excluded from production guardrail evidence unless explicitly enabled by a non-production flag.

**Transactional outbox** — Table written in the same database transaction as the state change, then relayed to consumers, guaranteeing at-least-once delivery without a message broker.

## Dependencies

[project-terminology](project-terminology.md).

## Acceptance criteria

- Every term used in an API or database document appears here or in the terminology file.
- Provider disambiguation table is updated whenever a provider's semantics change.

## Related documents

- [project-terminology](project-terminology.md)
- [integrations-overview](../07-integrations/integrations-overview.md)
- [release-lifecycle](../08-release-management/release-lifecycle.md)
