# ADR-025: Integration ingress is a separate deployable
## Status
Accepted — 2026-11-29.
## Context
Provider webhooks need a public URL that answers quickly and signs nothing but its own checks. The control-plane serves authenticated user traffic, and a deploy or restart of it must not drop provider deliveries. GitHub does not retry failed deliveries automatically.
## Decision
1. The ingress is its own service in its own repository (`Boredooms/releasemind-ingress`), deployed on Render, exposing `POST /webhooks/github` and `GET /health/ready`.
2. It verifies the HMAC signature on the raw body, rejects oversized bodies, and writes `webhook_deliveries` with `ON CONFLICT (provider, delivery_id) DO NOTHING`. It does not call GitHub and does not read tenant data.
3. Enrichment runs in the orchestrator (ADR-024), not in the ingress.
4. On a free Render plan the service sleeps and the first delivery after idle can fail. Production MUST use an always-on plan or an uptime monitor that keeps it warm, and failed deliveries are redelivered from the GitHub App's delivery list.
## Rationale
- A small public surface with no tenant logic limits what a forged request can reach.
- Independent deploys keep webhook intake available while the control-plane changes.
## Consequences
| Positive | Negative |
| --- | --- |
| Intake survives control-plane deploys | Another service and repository to deploy and monitor |
| Public endpoint holds only the webhook secret and a write-only database role | Cold starts on free hosting lose the first delivery until redelivered |
Rejected: hosting the webhook route in the control-plane (couples intake availability to API deploys), a queue-only intake through Redis (the outbox in PostgreSQL is the durable queue).
## Related
- [ADR-024](adr-024-github-connection-flow.md)
- [service-boundaries](../02-architecture/service-boundaries.md)