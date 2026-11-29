# Flagsmith Mock Testing

## Purpose

Define the mock provider that all local and CI tests use, and the behaviours it must support.

## Scope

Test double for Flagsmith.

## Why a mock

Tests must not depend on a live provider (rate limits, shared state, cost, nondeterminism). The mock also lets us simulate mismatch, drift and outage — impossible against the real service.

## Endpoints (mock)

| Method | Path | Purpose |
| --- | --- | --- |
| GET | `/api/v1/projects/{id}/` | project metadata |
| GET | `/api/v1/projects/{id}/features/` | feature list |
| GET | `/api/v1/environments/{key}/featurestates/` | environment states |
| POST | `/api/v1/environments/{key}/featurestates/{id}/` | update state |
| GET | `/api/v1/environments/{key}/segments/` | segments |
| POST | `/api/v1/environments/{key}/segments/` | create segment |
| GET | `/edge/v1/flags/` (edge probe) | evaluation probe |

These paths are **UNVERIFIED** against the live API; they reflect the documented management API shape and are isolated in the adapter (`FlagsmithClient`) so a correction touches one file.

## State model

In-memory, seeded per test: project → features → environment states → segments. Writes mutate state and record a `call_log`.

## Fault modes

| Mode | Effect |
| --- | --- |
| `fail_after(n)` | N successes then 500 |
| `timeout(ms)` | delay beyond client timeout |
| `stale_split(percent)` | reads report a different percentage |
| `disabled_feature` | `enabled=false` |
| `segment_missing` | create returns 404 |
| `eval_mismatch` | probe returns different flag value |

## Assertions the mock enables

- Applied percentage equals requested (happy path).
- Verification detects `stale_split` → mismatch → pause.
- Retry count and backoff sequence (from `call_log` timestamps).
- Breaker opens after N failures and stops calling.
- No write occurs for a rejected transition.

## Fidelity rules

- Response bodies mimic documented shapes with realistic ids (integers for feature ids).
- Unknown fields are ignored by the adapter (test with an extra field).
- No silent success: the mock always records what was written.

## Acceptance criteria

- All fault modes implemented and used by at least one test.
- Adapter is the only place with provider paths.
- Mock documented with the UNVERIFIED caveat.

## Related documents

- [flagsmith-verification](../07-integrations/flagsmith-verification.md)
- [contract-testing](contract-testing.md)
