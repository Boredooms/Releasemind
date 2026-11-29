# Render: integration-ingress

## Purpose

Configuration for the webhook and provider-callback service.

## Scope

One Render web service.

## Settings

| Setting | Value |
| --- | --- |
| Type | Web Service (Docker) |
| Dockerfile | `services/integration-ingress/Dockerfile` |
| Port | `8081` |
| Health check | `/health/ready` |
| Domain | `ingress.releasemind.app` |
| Public | yes (GitHub must reach it) |

## Required env

`DATABASE_URL`, `DATABASE_DIRECT_URL`, `REDIS_URL`, `GITHUB_APP_ID`, `GITHUB_PRIVATE_KEY`, `GITHUB_WEBHOOK_SECRET`, `INTERNAL_SERVICE_SECRET`, `APP_ENV`, `RUST_LOG`, OTLP vars.

## Exposure considerations

This is the only service that accepts unauthenticated traffic (webhooks). Protections:

- Signature verification before parsing.
- 5 MiB body cap enforced at the proxy and in code.
- Per-installation rate limits.
- No admin or read routes: the route table is limited to `/webhooks/*` and `/health/*`.
- Error responses are minimal; no provider internals leak.

A deliberate design choice: the ingress does **not** expose a general API, so a vulnerability here cannot read releases.

## GitHub App configuration

- Webhook URL: `https://ingress.releasemind.app/webhooks/github`
- Content type: `application/json`
- Secret: generated, stored in Render env
- Events: `push`, `pull_request`, `release`

Changing the URL requires updating the GitHub App settings; a mismatch means deliveries fail with 404 and the app shows "webhook not configured".

## Verification

```bash
curl -s -o /dev/null -w "%{http_code}" -X POST https://ingress.releasemind.app/webhooks/github
# 401 expected
```

A 401 with no body is the correct response to an unsigned request.

## Acceptance criteria

- Only webhook and health routes exposed.
- Signature failures produce 401 and zero writes.
- GitHub delivery log shows successful pings.

## Related documents

- [github-webhooks](../07-integrations/github-webhooks.md)
- [webhook-security](../10-security/webhook-security.md)
