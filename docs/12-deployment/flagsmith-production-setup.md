# Flagsmith Production Setup

## Purpose

Prepare the Flagsmith organisation and project used as the demo provider, and the path for customer projects.

## Scope

Provider-side configuration.

## Steps (demo project)

1. Create organisation `releasemind` and project `releasemind-demo-prod`.
2. Create environments: `production` (and `staging` in a separate project).
3. Create the feature `release_payment_v2`, default **disabled**, with a segment override capability.
4. Create the segment `payment_v2_canary` with a rule the orchestrator can update (percentage split or explicit identity list — see [flagsmith-rollout](../07-integrations/flagsmith-rollout.md)).
5. Generate an organisation API token with server-side scope; store in Render as `FLAGSMITH_ORGANIZATION_TOKEN`.
6. Note the project id, environment key and feature id; store in the release's integration config.
7. Verify: read project, read features, update the segment percentage, read back, and confirm the edge probe reflects the change.

## Customer projects

Customers connect their own project by pasting an API token in Settings. The token is encrypted at rest ([integration-secret-management](../07-integrations/integration-secret-management.md)) and validated by a read-only call at save time.

## Endpoint assumptions

Base URLs used: `https://api.flagsmith.com` (management) and `https://edge.api.flagsmith.com` (evaluation). Exact paths, payload fields and token headers are **UNVERIFIED** against the live API in this documentation set: confirm in the Flagsmith API explorer before implementation and correct the adapter. The adapter isolates all paths.

## What we never do

- Never create or delete environments/projects on the customer's behalf.
- Never use a personal API token; only organisation/project tokens scoped to the needed project.
- Never cache provider responses as truth: verification reads live.

## Verification checklist

- [ ] Token read-only probe succeeds at save.
- [ ] Percentage update reflected in a subsequent read.
- [ ] Edge probe returns the expected flag value.
- [ ] Invalid token produces a field error, not a 500.

## Acceptance criteria

- Demo project configured per this document.
- Live verification performed once in staging and recorded in [flagsmith-verification](../07-integrations/flagsmith-verification.md).
- Token stored encrypted.

## Related documents

- [flagsmith-integration](../07-integrations/flagsmith-integration.md)
- [ADR-007](../adr/adr-007-flagsmith-boundary.md)
