# Security Testing

## Purpose

Map every threat to an executable test and define the scheduled security checks.

## Scope

Automated security tests in CI plus recurring manual checks.

## Threat → test map

| Threat | Test |
| --- | --- |
| T1 cross-tenant | 12-resource matrix, RLS suite |
| T2 stolen key | revoked key 401, cross-project 403 |
| T3 forged webhook | tampered body 401, no rows |
| T4 unauthorised approval | role matrix + self-approval |
| T5 replay | duplicate idempotency key, replayed webhook delivery |
| T6 duplicate transitions | 20 concurrent advances |
| T7 provider compromise | secret scan, response body scan |
| T8 malicious telemetry | synthetic-in-prod → unknown, unattributed excluded |
| T9 SSRF | integration config rejects arbitrary host |
| T10 injection | filter payloads → 422/empty |
| T11 broken access control | route × role matrix |
| T12 insider | policy edit after start rejected |
| T13 supply chain | CI gates (audit, licence, SHA pins) |

## Automated checks

| Check | Frequency |
| --- | --- |
| Secret scanning (repo + bundle) | every push |
| Dependency audit | every push + nightly |
| AuthZ matrix | every PR |
| Header/CORS assertions | every PR |
| Auth token edge cases | every PR |
| RLS suite | every PR |

## Manual/periodic

| Activity | Cadence |
| --- | --- |
| Token rotation drill | quarterly |
| Cross-tenant spot check in staging | each milestone |
| Dependency review | monthly |
| Permission matrix review against UI | each milestone |
| Third-party penetration test | pre-GA (planned, not scheduled) |

## Tooling

No DAST in v1. Static analysis: `clippy` with security-relevant lints, `cargo deny`, `bun audit`, `eslint-plugin-security` (selected rules), gitleaks.

## Tests that must exist before launch

1. Cross-tenant matrix complete.
2. Webhook tamper test.
3. Synthetic-in-production refusal.
4. Injection payload suite.
5. Bundle secret scan.

## Reporting

Security test failures block merge. A failing test may be fixed or the risk documented — never skipped silently; skipped tests need an owner and a date.

## Acceptance criteria

- Every threat row has a test or a documented manual check.
- All five pre-launch tests exist and pass.
- No security test disabled without an entry in the risk register.

## Related documents

- [threat-model](../10-security/threat-model.md)
- [vulnerability-response](../10-security/vulnerability-response.md)
