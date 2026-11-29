# ADR-024: GitHub connection flow (GitHub App, signed webhooks, enrichment)
## Status
Accepted — 2026-11-29.
## Context
ReleaseMind needs pull request, check and workflow data to explain what changed in a release. A personal access token would be long-lived and tied to one person. Webhooks arrive from the public internet and can be forged, replayed or delivered more than once.
## Decision
1. Access is a GitHub App (`GITHUB_APP_ID`, `GITHUB_PRIVATE_KEY`). The app authenticates with an RS256 JWT that expires after 9 minutes (GitHub's maximum is 10) and exchanges it for an installation token.
2. Installation tokens are cached in memory for at most 50 minutes (GitHub issues 60) and are never written to the database, logs or API responses.
3. The repository comes from `projects.repository_full_name` (`owner/name`), editable with `PUT /api/v1/projects/{id}/repository`. No repository is hardcoded. The value is validated as `owner/name` with a restricted character set.
4. `GET /api/v1/integrations/github/status?project_id=` reports whether the app is configured (and which variables are missing), whether it is installed on the project's repository, and records the installation as an `integrations` row. No credential is stored for that row because the app key is the credential.
5. Webhooks are received by the integration ingress (ADR-025). It verifies `X-Hub-Signature-256` with HMAC-SHA256 in constant time over the raw body and stores one row per `(provider, delivery_id)`. A second delivery with the same id is acknowledged and not stored again.
6. The orchestrator tick claims stored deliveries and enriches them: `pull_request`, `check_run` and `workflow_run` events update `release_changes` (PR state, base branch, checks, workflow runs, CI status) for the open release of every project mapped to that repository. Other events are marked processed and ignored. A failed enrichment is recorded on the delivery and never blocks outbox handling.
7. `POST /api/v1/integrations/github/enrich` pulls one pull request on demand and links it to a release. `GET /api/v1/integrations/github/pulls` lists live pull requests with their checks. `GET /api/v1/releases/{id}/changes` returns stored changes.
8. Cross-tenant lookups from a webhook use SECURITY DEFINER functions (`webhook_claim`, `webhook_mark_processed`, `projects_for_repository`) that expose only what the processor needs. Every write after that carries `organization_id`.
## Rationale
- An app scopes access to selected repositories and rotates its tokens by itself.
- Constant-time HMAC and delivery-id deduplication handle forged and repeated deliveries without trusting GitHub's retry behaviour.
- Storing first and enriching later keeps the ingress fast and lets enrichment be retried.
## Consequences
| Positive | Negative |
| --- | --- |
| No long-lived user token; installation token never persisted | The app private key is a high-value secret held by the control-plane and orchestrator |
| Webhook replay and forgery are rejected at the edge | A repository belonging to two projects is enriched into both open releases |
Rejected: a personal access token (long-lived, user-bound), enriching inside the ingress (couples a public endpoint to tenant data), polling instead of webhooks (slower and rate-limit bound).
## Related
- [ADR-025](adr-025-integration-ingress-placement.md)
- [ADR-022](adr-022-flagsmith-connection-flow.md)
- [integrations-schema](../06-database/integrations-schema.md)