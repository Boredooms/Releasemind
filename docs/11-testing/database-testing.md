# Database Testing

## Purpose

Prove that schema constraints, RLS and migrations behave as documented.

## Scope

Schema-level tests.

## Constraint tests

| Constraint | Test |
| --- | --- |
| One open release per project | two inserts → second fails with a unique violation surfaced as 409 |
| One active stage per release | partial unique index enforced |
| `verified_at` requires `verified = true` | direct insert with `verified_at` only fails CHECK |
| Percentage 1–100 | 0 and 101 rejected |
| Composite tenant FK | linking a release to another org's project fails |
| Approval TTL | `expires_at > created_at` |
| Outbox status enum | invalid value rejected |
| Audit append-only | UPDATE/DELETE denied to the app role |

## RLS tests

Run as the application role with `app.organization_id` set:

| Test | Expectation |
| --- | --- |
| Select own org rows | visible |
| Select other org rows | zero |
| No session var | zero (fail-closed) |
| Insert with mismatched org | rejected |

## Migration tests

1. Apply all migrations to an empty database → success.
2. Re-apply → no-op.
3. Apply to a database seeded with M0 data → success.
4. Down migration (where provided) → success, data preserved as documented.
5. Schema dump compared to a committed snapshot; an unexpected diff fails CI.

## Index verification

`EXPLAIN` assertions for the four critical queries:

| Query | Expected |
| --- | --- |
| Open release by project | index scan on `(project_id, status)` |
| Active stage by release | index scan |
| Events for window | index scan on `(release_id, occurred_at)` |
| Audit by release | index scan on `(release_id, occurred_at)` |

A test fails if a sequential scan appears on these tables above 100 rows.

## Data integrity scripts

Referential checks run nightly against staging: orphan stages, orphan approvals, windows without stages. Zero expected.

## Acceptance criteria

- Every documented constraint has a test.
- RLS fail-closed proven.
- Migration snapshot committed and checked.

## Related documents

- [migrations-strategy](../06-database/migrations-strategy.md)
- [row-level-security](../06-database/row-level-security.md)
