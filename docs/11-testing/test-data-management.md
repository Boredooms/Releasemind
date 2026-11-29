# Test Data Management

## Purpose

Define fixtures, seeding and the rules that keep test data safe and reproducible.

## Scope

All test data.

## Principles

1. No production data, ever — including anonymised exports.
2. Fixtures are code (builders), not SQL dumps.
3. Seeded data is deterministic: same seed → same rows.
4. Each test owns its data; no cross-test dependencies.
5. Time is injected, never "now".

## Builders

```rust
let org = OrgBuilder::new().name("PayFlow").create(&pool).await;
let project = ProjectBuilder::new(org.id).name("proj_payflow").create(&pool).await;
let release = ReleaseBuilder::new(project.id)
    .feature("release_payment_v2").stages(&[1,5,10,25,50,100]).create(&pool).await;
```

Builders set required fields, timestamps from the test clock, and never random ids that break assertions.

## Canonical seed

| Entity | Values |
| --- | --- |
| Organisation | PayFlow |
| Project | proj_payflow |
| Release | Payment Engine V2 / rel_payments_v2_001 |
| Feature | release_payment_v2 |
| Segment | payment_v2_canary |
| Stages | 1, 5, 10, 25, 50, 100 % |

Used by E2E, the demo generator and screenshots. One seed, one story — prevents drift between docs and tests.

## Sensitive-looking fixtures

Use obviously fake data: `demo@payflow.test`, `https://github.com/payflow/demo-app`. Never a real domain that could receive email.

## Cleanup

- Unit: none needed (pure).
- Integration: database per test, dropped automatically.
- E2E: organisations created per test are deleted after the run by the seed helper.
- Load: staging only, with synthetic source and a cleanup job.

## Email capture

Resend is replaced by a capture transport in tests; assertions read the captured message. Real sending is disabled in every non-production environment.

## Size discipline

Fixtures stay small (≤ 1 000 rows) except where a scenario requires volume; volume fixtures are generated, never committed.

## Acceptance criteria

- Builders used everywhere (no raw inserts in tests).
- Seed matches the documented demo.
- No test sends real email or hits a real provider.

## Related documents

- [testing-strategy](testing-strategy.md)
- [telemetry-simulation-testing](telemetry-simulation-testing.md)
