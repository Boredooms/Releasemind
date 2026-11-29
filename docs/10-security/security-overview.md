# Security Overview

## Purpose

State the security model, the control set and where each control is enforced.

## Scope

Whole platform. Threats in [threat-model](threat-model.md).

## Assets

| Asset | Impact if compromised |
| --- | --- |
| Provider credentials (Flagsmith token, GitHub key) | full control of customer feature exposure |
| Release state and approvals | unauthorised rollout |
| Audit history | loss of accountability |
| Telemetry data | customer business metrics exposure |
| Operator identities | impersonation, approval abuse |
| Database | everything |

## Trust boundaries

```mermaid
flowchart LR
  B[Browser] -->|JWT| A[Control Plane]
  G[GitHub] -->|HMAC| I[Ingress]
  C[Customer app] -->|API key| T[Telemetry]
  A --> P[(PostgreSQL)]
  O[Orchestrator] -->|token| F[Flagsmith]
  A --> K[Clerk]
```

Each boundary requires authentication; none is implicitly trusted.

## Control set

| Control | ID | Where |
| --- | --- | --- |
| JWT verification (RS256, iss, aud, exp) | SEC-01 | [authentication-security](authentication-security.md) |
| Role-based authorisation, server-side | SEC-02 | [authorization-security](authorization-security.md) |
| Tenant scoping + RLS | SEC-03 | [tenant-isolation-security](tenant-isolation-security.md) |
| Webhook signature verification | SEC-04 | [webhook-security](webhook-security.md) |
| Secret encryption + rotation | SEC-05 | [secret-management](secret-management.md), [encryption](encryption.md) |
| Rate limiting | SEC-06 | [rate-limiting-security](rate-limiting-security.md) |
| Append-only audit | SEC-07 | [audit-security](audit-security.md) |
| Dependency and image scanning | SEC-08 | [dependency-security](dependency-security.md), [supply-chain-security](supply-chain-security.md) |
| Secure deployment defaults | SEC-09 | [secure-deployment](secure-deployment.md) |
| Vulnerability response | SEC-10 | [vulnerability-response](vulnerability-response.md) |
| Data minimisation and retention | SEC-11 | [data-privacy](data-privacy.md) |
| Integration hardening | SEC-12 | [integration-security](integration-security.md) |

## Non-negotiables

1. No provider credential in the browser, ever.
2. Missing telemetry is never treated as healthy.
3. No release transition without an audit record.
4. Cross-tenant access returns 404.
5. AI cannot authorise a rollout.
6. Verification precedes "applied".

## Threat coverage

Every entry in [threat-model](threat-model.md) names a control above and a test in [security-testing](../11-testing/security-testing.md).

## Reporting

Security issues: `security@releasemind.app` (placeholder until the domain is live). See `docs/10-security/vulnerability-response.md` for the process.

## Acceptance criteria

- Every control has an implementation location and a test.
- No control relies solely on client-side enforcement.
- Threat model reviewed each milestone.

## Related documents

- [threat-model](threat-model.md)
- [api-security](api-security.md)
