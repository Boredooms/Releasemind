# ADR-022: Flagsmith connection flow (verify live, then seal, then record)

## Status
Accepted — 2026-11-29.

## Context
ReleaseMind needs a provider credential per customer to read and change rollout state in Flagsmith. Earlier setup used environment variables and SQL. A user must be able to connect Flagsmith from the product, and a credential that was never proven valid must not be recorded as a working connection.

## Decision
1. `POST /api/v1/integrations/flagsmith` takes `{project_id, token, environment, flagsmith_project_id?}` and requires `integration:manage`.
2. The control-plane first reads the provider with the submitted token (`GET /projects/`, `GET /environments/?project=`). An invalid token, an unknown project or an unknown environment is refused with `integration.invalid_credentials`, `integration.project_not_found` or `integration.environment_not_found`, and nothing is stored.
3. Only then is the token sealed with AES-256-GCM (fresh 96-bit nonce, `integrations.id` as associated data, key version stored) and recorded. Reconnecting reuses the row id so the associated data stays valid.
4. The API never returns the token or ciphertext. Only the last four characters are stored for display, and only for tokens of 12 characters or more. The audit log records provider, project and environment, never the credential.
5. The project's `settings` receive `flagsmith_project_id` and `flagsmith_environment`, so the rollout path needs no manual mapping. `PUT /projects/{id}/mapping` edits these and `business_metric`.
6. `POST /integrations/flagsmith/test` re-reads the provider through the stored credential and records `connected`, `invalid_credentials` or `unreachable`. `POST /projects/{id}/flagsmith/provision` creates the feature, the percentage-split segment and the enabled override if missing, then reads them back before reporting `verified`.
7. The orchestrator resolves the sealed credential per project. The `FLAGSMITH_ORGANIZATION_TOKEN` environment variable remains only as a fallback for the demo organisation.
8. Disconnecting soft-deletes the row, wipes the credential and pauses running releases that depended on it.

## Rationale
- A write-only, verified credential removes the largest operational risk (a silently invalid token halting rollouts).
- Associated data stops a copied ciphertext from working on another row.
- Provisioning with read-back keeps the invariant that provider writes are verified before they are recorded.

## Consequences
| Positive | Negative |
| --- | --- |
| No SQL or env edits to connect a customer | one organisation key grants whatever that key grants in Flagsmith |
| Credential never leaves the server | rotating `ENCRYPTION_KEY` needs a re-seal job (key version is stored for it) |

Rejected: storing the token in plaintext behind RLS (a database leak exposes it), verifying lazily at first rollout (the first failure would be during a release), a Redis-held credential (not durable).

## Related
- [flagsmith-verification](../07-integrations/flagsmith-verification.md)
- [integrations-schema](../06-database/integrations-schema.md)
- [ADR-021](adr-021-pass-streak-hysteresis.md)