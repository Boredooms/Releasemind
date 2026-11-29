# Flagsmith Management API

## Purpose

Document which Flagsmith Management API operations ReleaseMind uses, how they are called, and where uncertainty remains.

## Scope

Server-side administrative calls only. Evaluation in [flagsmith-evaluation](flagsmith-evaluation.md).

## Documentation basis

Official docs: <https://docs.flagsmith.com> · API Explorer: <https://api.flagsmith.com/api/v1/docs/>

**Verification status:** the operations below follow the documented v1 Management API shape as of the documentation review date (`Verified: 2026-11-28`, docs review only). Exact paths, query parameters and payload fields **must be confirmed against the API Explorer for the account's Flagsmith version** before implementation. Anything not confirmed is treated as an adapter detail, isolated in `crates/integrations/flagsmith`.

> **UNVERIFIED:** provider-specific field names for percentage split rules, and whether segment updates replace or merge rules, depend on the deployed version. The adapter must be written against recorded fixtures from the target instance, not assumptions.

## Authentication

```http
Authorization: Api-Key <organisation_api_key>
```

Verified 2026-11-29: organisation API keys use the `Api-Key` scheme; `Token` is for user tokens (see [flagsmith-verification](flagsmith-verification.md#live-verification-log)). Scope: the key's project access. ReleaseMind stores one token per organisation (encrypted) and never exposes it to the browser. Requests use `FLAGSMITH_API_URL` as base.

## Operations used

| Purpose | Operation shape | Notes |
| --- | --- | --- |
| List projects | `GET /projects/` | validates token, returns ids/names |
| Read environment | `GET /environments/{environment_api_key}/` | resolves environment metadata |
| List features | `GET /projects/{project_id}/features/` | feature inventory |
| Read feature states | `GET /environments/{environment_api_key}/featurestates/` | default state per feature |
| List segments | `GET /projects/{project_id}/segments/` | segment inventory |
| Read segment | `GET /projects/{project_id}/segments/{segment_id}/` | rules, overrides |
| Update segment | `PUT/PATCH /projects/{project_id}/segments/{segment_id}/` | yes/no — see below |
| Read feature state | `GET /environments/{environment_api_key}/featurestates/{id}/` | targeted state |
| Update feature state | `PATCH /environments/{environment_api_key}/featurestates/{id}/` | used only for kill switch |
| List identities | not used | privacy: no identity enumeration |

Every path above is an adapter implementation detail. ReleaseMind's own API never exposes them (see [flagsmith-api](../05-api/flagsmith-api.md)).

## Percentage split update strategy

The write path for progressive delivery:

1. Read the segment.
2. Locate the existing percentage-split rule for the target feature/environment.
3. Replace **only** the split percentage; preserve conditions, other rules and feature overrides.
4. Send the update using the whole segment representation (many APIs require full replacement on update — confirm with the Explorer).
5. Read back and compare ([flagsmith-verification](flagsmith-verification.md)).

If the provider requires `PUT` with a full body, the adapter builds that body from the freshly read segment to avoid dropping conditions added by another tool between read and write. A `If-Match`-style guard is unavailable; hence the reconcile-first rule on timeouts.

## Response handling

| Response | Adapter behaviour |
| --- | --- |
| 2xx | parse, store `provider_request_id` when present |
| 400 | `InvalidResponse` — log body hash, no retry |
| 401/403 | `Unauthorized` — mark integration `invalid_credentials`, no retry |
| 404 | `NotFound` — resource deleted externally; drift handling |
| 409 | `Conflict` — re-read, retry once if desired state differs |
| 429 | `RateLimited` — respect `Retry-After`, requeue |
| 5xx | `Unavailable` — retry with jitter, breaker |
| timeout | `Timeout` — **reconcile before retry** |

## Rate limits

> **UNVERIFIED:** rate limits are plan-dependent. ReleaseMind enforces self-imposed concurrency of 8 concurrent management calls per instance and backoff on 429 with `Retry-After`.

## Request hygiene

- `User-Agent: ReleaseMind/<version>` and `X-Correlation-Id` header.
- No request body logging; only method, path template, status, duration.
- Response bodies stored only for observed-state snapshots (truncated, redacted).

## Contract tests

Recorded fixtures per operation in `crates/integrations/flagsmith/tests/fixtures/`, replayed with `wiremock`. A daily staging job performs one real read and one real write+revert against the `ReleaseMind CI` project. Failure of the daily job opens an incident.

## Version drift

If the provider changes a response shape, `deserialize` fails and the adapter returns `InvalidResponse` with the offending field path. The release pipeline blocks on contract-test failure before deployment, so drift is caught in CI, not production.

## Dependencies

[flagsmith-integration](flagsmith-integration.md).

## Acceptance criteria

- Every operation used is listed here; no undocumented call exists in the adapter (code review rule).
- Fixtures cover success, 401, 404, 429 and 5xx.
- No provider path appears outside the adapter crate.

## Related documents

- [flagsmith-segments](flagsmith-segments.md)
- [flagsmith-rollout](flagsmith-rollout.md)
