# Product Vision

## Purpose

State the long-term intent and the principles that constrain growth.

## Scope

Vision and strategic direction. Not a delivery plan; see [product-roadmap](product-roadmap.md).

## Vision statement

> Every production change carries its own evidence of safety, and every team can prove — months later — exactly why a release advanced, paused or rolled back.

## The problem with the current state

Progressive delivery today is assembled from parts: a flag tool for exposure, a dashboard for metrics, a chat thread for approval, a document for the postmortem. The connection between them is human memory. When a release goes wrong, the evidence is reconstructed after the fact, often incorrectly.

## Vision principles

1. **Evidence over opinion.** A stage advances because a deterministic guardrail evaluated attributed telemetry, not because someone felt confident.
2. **Human authority is explicit.** Approval is a first-class, recorded, time-bound object — not a thumbs-up in chat.
3. **The provider stays the provider.** ReleaseMind orchestrates Flagsmith; it does not absorb it.
4. **Reversibility is designed, not hoped for.** Every stage has a defined pause and rollback path with stated limits (for example: a flag cannot undo a completed payment or a database migration).
5. **History is a product feature.** Release Memory and Autopsy turn past outcomes into faster future decisions.
6. **Deterministic core, probabilistic edges.** AI may summarise, explain and hypothesise; policy enforcement is code.

## Five-year shape

| Horizon | Capability |
| --- | --- |
| Now | Single-region SaaS, Flagsmith-native releases, guardrails, approvals, audit |
| +1 year | Multi-provider adapters (additional flag providers behind the same interface), richer telemetry sources, experiment statistics |
| +2 years | Automated canary analysis with statistical baselines, change-risk models trained on Release Memory |
| +3 years | Org-wide release policy as code, compliance evidence export, self-hosted control plane |

## Non-goals (permanent)

- Becoming a general observability platform.
- Becoming a CI/CD executor or build system.
- Replacing Flagsmith's evaluation engine.
- Autonomous deployment without human-approved policy.

## Success measures

| Metric | First-year target |
| --- | --- |
| Releases orchestrated per active project per month | ≥ 8 |
| Stage transitions with complete audit chain | 100 % |
| Mean time to reconstruct a release decision | < 2 minutes |
| Guardrail decisions reproduced bit-identically from stored inputs | 100 % |
| Unattributed telemetry treated as evidence | 0 incidents |

## Dependencies

[problem-statement](problem-statement.md), [competitive-landscape](competitive-landscape.md).

## Acceptance criteria

- Roadmap items in [product-roadmap](product-roadmap.md) map to a horizon above.
- No feature in the catalogue violates a vision principle.

## Related documents

- [product-overview](product-overview.md)
- [product-positioning](product-positioning.md)
- [jobs-to-be-done](jobs-to-be-done.md)
