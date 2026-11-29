# Product Overview

## Purpose

Summarise what ReleaseMind is, who it serves, and the boundary between ReleaseMind and the systems it orchestrates.

## Scope

Product-level definition. Requirements detail lives in [product-requirements](product-requirements.md); architecture in [system-overview](../02-architecture/system-overview.md).

## What it is

ReleaseMind is a **release intelligence and progressive delivery platform**. It joins five activities that engineering teams today perform in separate tools:

1. **Change context** — what changed (GitHub PRs, commits, files, risk signals).
2. **Feature control** — which flags gate the change (Flagsmith).
3. **Progressive exposure** — ordered rollout stages with canary targeting.
4. **Evidence** — production telemetry attributed to the release, evaluated by deterministic guardrails.
5. **Governance** — approvals, audit, incident reports and historical memory.

## The one-sentence definition

> ReleaseMind is the system of record for **how** a change was released, and the enforcement point for **whether it may continue**.

## Boundary with Flagsmith

| Concern | Flagsmith | ReleaseMind |
| --- | --- | --- |
| Feature definitions, states, values | ✅ owns | references |
| Segment rules and percentage splits | ✅ owns | computes and writes desired values |
| Identity evaluation | ✅ owns | probes for verification |
| Release stages and ordering | — | ✅ owns |
| Guardrails and thresholds | — | ✅ owns |
| Approvals and roles | — | ✅ owns |
| Telemetry ingestion and aggregation | — | ✅ owns |
| Audit trail and incident intelligence | — | ✅ owns |

ReleaseMind MUST NOT build a competing flag evaluation engine, and Flagsmith MUST NOT be used as the release approval system.

## Demonstration scenario (canonical)

Fictional fintech **PayFlow** releases **Payment Engine V2** behind `release_payment_v2` in Flagsmith environment `Production`, using segment `payment_v2_canary` with stages 1 → 5 → 10 → 25 → 50 → 100 %.

- Healthy window: 99.2 % success, 0.8 % failure, P95 280 ms, 1,000 samples → `PASS`, approval requested.
- Regression window: 2.4 % failure, P95 620 ms → `BLOCK`, stage paused, rollback under approval policy.

Synthetic telemetry is always labelled `source=synthetic`. **Flagsmith writes, read-backs and identity evaluations are real.**

## What the first release delivers

A complete vertical slice: authenticate → create organisation and project → connect Flagsmith and GitHub → create a release → run stages at 1 % and 10 % → collect telemetry → evaluate guardrails → approve → verify the real Flagsmith change → block on regression → rollback under approval → produce an audit report.

## Dependencies

None. This is the root product document.

## Acceptance criteria

- Every feature in [feature-catalog](feature-catalog.md) traces to a requirement in [functional-requirements](functional-requirements.md).
- The Flagsmith boundary table matches [flagsmith-integration](../07-integrations/flagsmith-integration.md).

## Related documents

- [product-vision](product-vision.md)
- [problem-statement](problem-statement.md)
- [product-scope](product-scope.md)
- [mvp-definition](mvp-definition.md)
