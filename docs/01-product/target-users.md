# Target Users

## Purpose

Identify the organisations and roles ReleaseMind is built for, so that permissions, screens and defaults match real workflows.

## Scope

Segments and roles. Individual personas in [user-personas](user-personas.md).

## Organisation segments

| Segment | Size | Characteristics | Primary need |
| --- | --- | --- | --- |
| **Series A–C product engineering** | 20–150 engineers | Ships daily, uses feature flags, one or two production services | Stop regressions at 1 % without a dedicated release team |
| **Fintech and regulated platforms** | 50–500 engineers | Change approval is an audit requirement | Provable approval chain and immutable evidence |
| **Platform / release engineering teams** | 5–30 platform engineers | Own release tooling for many product teams | Standardised policy, org-wide visibility |
| **Solo technical founder** | 1–5 | Uses Flagsmith free tier | Simple, safe rollout without process overhead |

## Roles inside an organisation

ReleaseMind defines six roles. The permission matrix is authoritative in [api-authorization](../05-api/api-authorization.md).

| Role | Typical person | Primary actions |
| --- | --- | --- |
| `owner` | CTO, head of engineering | Billing, org settings, delete organisation, all admin actions |
| `admin` | Platform lead | Manage projects, integrations, policies, members, API keys |
| `release_manager` | Senior engineer, release captain | Create and operate releases, request approvals, pause, propose rollback |
| `approver` | Staff engineer, SRE, on-call lead | Approve or reject stage transitions and rollbacks |
| `developer` | Product engineer | View releases, link changes, submit telemetry keys, comment (no approvals) |
| `viewer` | Support, analyst, auditor | Read-only across permitted projects |

## Role separation rules

- The actor who **requests** an approval MAY also approve only if the org enables `allow_self_approval` (default false).
- Approval requires `approver`, `admin` or `owner`.
- Rollback approval requires the same privilege as forward approval.
- `developer` cannot read raw integration secrets, only masked metadata.

## Anti-personas

| Anti-persona | Why out of scope |
| --- | --- |
| Non-technical marketing user running campaigns | No experimentation-broadcast features in v1 |
| Security auditor needing SOC 2 report generation | Evidence export is roadmap, not MVP |
| Data scientist needing statistical experimentation suite | Experiment Lab v1 is comparative, not a stats platform |

## Environment assumptions

- Browser: latest Chrome, Edge, Firefox, Safari 16+.
- Screen: 1280×800 minimum supported, 1440×900 primary design target.
- Network: corporate proxies must not break the SPA; API is same-region.

## Dependencies

[product-positioning](product-positioning.md).

## Acceptance criteria

- Every role in the table exists as an enum in `memberships.role`.
- Default role on invitation is `developer`.
- Permission tests cover every role × resource pair in the matrix.

## Related documents

- [user-personas](user-personas.md)
- [jobs-to-be-done](jobs-to-be-done.md)
- [api-authorization](../05-api/api-authorization.md)
