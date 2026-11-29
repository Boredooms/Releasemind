# Competitive Landscape

## Purpose

Position ReleaseMind against adjacent tools and record which gaps are real versus perceived.

## Scope

Market comparison. No claims about competitor pricing beyond what is publicly documented; treat as `UNVERIFIED` unless checked.

## Landscape

| Tool / category | Strength | Limitation relative to ReleaseMind |
| --- | --- | --- |
| **Flagsmith** | Open-source flag management, segments, percentage splits, self-hosting | No release lifecycle, no guardrail evidence, no approval chain, no release memory |
| **LaunchDarkly** | Mature targeting, experimentation, release guardrails in some tiers | Flag-centric; release process still lives outside the tool for many teams |
| **Unleash** | Open-source, gradual rollout strategies | No telemetry-driven decisions or audit-grade approval |
| **Split / Statsig** | Experimentation and stats rigor | Optimised for experiments, not production release governance |
| **Argo Rollouts / Flagger** | Traffic splitting for Kubernetes workloads | Workload-level, no business metrics, no multi-tenant record |
| **Datadog / Grafana / Honeycomb** | Observability depth | No release attribution, no decision authority |
| **GitHub Actions / Jenkins** | Deployment execution | No exposure governance or evidence |
| **Launch Control-style hackathon tools** | End-to-end narrative demos | Usually simulate provider operations rather than performing verified writes |

## Where ReleaseMind wins

1. **Verification-first integration.** The product's credibility rests on read-back of the real provider state.
2. **Explicit `UNKNOWN`.** Most tools model only pass/fail.
3. **Vendor-neutral release record.** The release history survives even if the flag provider changes.
4. **Approval as an object**, not a chat message.
5. **Post-incident reconstruction** as a built-in artefact.

## Where ReleaseMind is weaker (honest limits)

| Limit | Mitigation |
| --- | --- |
| Single provider in v1 | `FlagProvider` trait; ADR-007 records the boundary |
| No traffic-level canary | Deliberate: flag-level delivery, documented in [progressive-delivery](../08-release-management/progressive-delivery.md) |
| No advanced statistics | Comparative metrics only; experiment stats deferred |
| No on-prem in v1 | Roadmap Q4+ |
| No mobile SDK | REST ingest only |

## Differentiation test

A prospect should choose ReleaseMind if at least two are true:

- They already use Flagsmith and want governance around it.
- Change approval must be provable to an auditor.
- Regressions were shipped at high exposure because low-exposure evidence was not evaluated.
- Post-incident reconstruction currently takes hours.

## Dependencies

[product-positioning](product-positioning.md).

## Acceptance criteria

- No competitor capability is asserted without a public source or marked `UNVERIFIED`.
- Limits table is updated when a roadmap item ships.

## Related documents

- [product-vision](product-vision.md)
- [product-roadmap](product-roadmap.md)
