# Product Positioning

## Purpose

Define how ReleaseMind differs from feature-flag platforms, progressive-delivery tools, and CI/CD systems, and the claim it can defensibly make.

## Scope

Positioning, differentiation and messaging. Competitive detail in [competitive-landscape](competitive-landscape.md).

## Position statement

> For platform and release engineering teams who run production changes behind feature flags, **ReleaseMind** is a release intelligence and progressive delivery platform that turns production telemetry into deterministic, auditable release decisions — unlike flag dashboards that show exposure but cannot decide, or CI systems that deploy but cannot govern exposure.

## Category map

| Category | Example tools | What they do | Gap ReleaseMind fills |
| --- | --- | --- | --- |
| Feature management | Flagsmith, LaunchDarkly, Unleash | Flag state, targeting, evaluation | No release lifecycle, no guardrail evidence, no approval chain |
| Progressive delivery | Argo Rollouts, Flagger | Traffic shifting for workloads | Service-level, not flag-level; no business metrics, no multi-tenant release record |
| Observability | Datadog, Grafana | Metrics and alerting | No release attribution, no decision authority |
| CI/CD | GitHub Actions, Jenkins | Build and deploy | No exposure control or evidence gate |
| Release orchestration | ReleaseMind | Release lifecycle, guardrails, approvals, verification, audit | — |

## Differentiation pillars

1. **Flagsmith-native, not Flagsmith-replacement.** Real Management API writes, real read-back, real identity evaluation. No shadow flag store.
2. **Deterministic guardrails with an explicit `UNKNOWN`.** Absence of evidence is a first-class outcome.
3. **Approvals bound to a transition.** Single-use, expired, actor-checked, audited.
4. **Verification before confirmation.** A write is not "done" until read-back matches the intent.
5. **Release Memory.** Historical outcomes become release risk input and operator context.
6. **Rust enforcement core.** Typed state machine, idempotent commands, outbox delivery.

## Claims ReleaseMind can make

- "Every stage transition is reproducible from stored evidence."
- "We never mark a rollout applied without verifying the provider's state."
- "Missing telemetry produces `UNKNOWN`, not `HEALTHY`."

## Claims ReleaseMind must not make

- "Guarantees your release is safe."
- "Replaces your observability stack."
- "Automatically fixes a broken release."
- "Works with any flag provider" (only Flagsmith in v1; adapter interface exists for future providers).

## Tagline usage

Primary: **Deploy with confidence. Release with evidence.**
Secondary: **Flagsmith controls exposure. ReleaseMind controls the release.**

## Dependencies

[competitive-landscape](competitive-landscape.md), [product-vision](product-vision.md).

## Acceptance criteria

- Marketing copy uses only claims in the allowed list.
- Every differentiator pillar is implemented by at least one requirement.

## Related documents

- [product-overview](product-overview.md)
- [problem-statement](problem-statement.md)
- [feature-catalog](feature-catalog.md)
