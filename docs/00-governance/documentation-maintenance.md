# Documentation Maintenance

## Purpose

Keep the corpus accurate as the product evolves: define ownership, review cadence, automated checks and the correction workflow.

## Scope

Maintenance of `docs/` after initial publication. Extends [documentation-versioning](documentation-versioning.md).

## Ownership

| Section | Owner role | Review cadence |
| --- | --- | --- |
| 00 governance | Documentation reviewer | quarterly |
| 01 product | Product owner | per milestone |
| 02 architecture, ADRs | Principal architect | per material change |
| 03 backend | Rust lead | per service change |
| 04 frontend | Design lead + frontend lead | per design change |
| 05 API | API owner | per route change |
| 06 database | Database engineer | per migration |
| 07 integrations | Integration engineer | per provider change |
| 08 release domain | Architect + QA | per policy change |
| 09 observability | SRE | quarterly |
| 10 security | Security engineer | per threat-model change |
| 11 testing | QA lead | per milestone |
| 12 deployment | DevOps | per provider change |
| 13 agents | Architect | per agent policy change |
| 14 operations | SRE | quarterly |
| 15 implementation | Delivery lead | weekly during build |

## Trigger checklist

Update documentation when any of these happens:

- A route, request or response field changes → API doc, OpenAPI, frontend client types.
- A migration lands → database doc, ER model, backup/retention notes.
- A provider plan or limit changes → integration doc + verification date.
- A new permission is introduced → roles table in [api-authorization](../05-api/api-authorization.md), [route-permissions](../04-frontend/route-permissions.md), RBAC matrix.
- A guardrail threshold default changes → [guardrail-engine](../08-release-management/guardrail-engine.md) + [release-policies-schema](../06-database/release-policies-schema.md).
- An ADR is accepted → [adr/README.md](../adr/README.md) register + affected architecture documents.

## Automated checks

| Check | Script | Fails build |
| --- | --- | --- |
| Relative links | `scripts/check-doc-links.sh` | yes |
| Orphan files (not in index) | `scripts/check-doc-index.sh` | yes |
| Empty or stub files (< 40 words) | `scripts/check-doc-stubs.sh` | yes |
| Mermaid syntax | `scripts/check-mermaid.sh` (mermaid-cli) | yes |
| Env parity | `scripts/check-env-parity.sh` | yes |
| API parity | `scripts/check-api-parity.sh` | yes |

## Correction workflow

1. Raise a documentation issue using the defect label.
2. Fix in the same PR as the code change when the defect was caused by code.
3. Regenerate [documentation-index.md](documentation-index.md) when files are added or renamed.
4. Record provider re-verification dates in the affected document header line.

## Staleness rules

- A provider document older than 180 days is `stale` and must be re-verified before being cited in a decision.
- An ADR that has not been revisited for 12 months and whose reconsideration trigger is met is auto-flagged `review`.

## Dependencies

[documentation-standards](documentation-standards.md), [documentation-versioning](documentation-versioning.md).

## Acceptance criteria

- CI blocks merges that break links or introduce orphan files.
- Every section has a named owner.
- No document references a provider plan without a verification date.

## Related documents

- [documentation-index](documentation-index.md)
- [github-actions-ci](../12-deployment/github-actions-ci.md)
