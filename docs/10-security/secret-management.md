# Secret Management

## Purpose

Define where secrets live, who can use them and how they rotate.

## Scope

All platform and tenant secrets. Envelope details in [encryption](encryption.md); integration specifics in [integration-secret-management](../07-integrations/integration-secret-management.md).

## Storage matrix

| Secret | Store | Access |
| --- | --- | --- |
| `DATABASE_URL` / `DATABASE_DIRECT_URL` | Render env | control-plane, orchestrator, telemetry, maintenance, ingress |
| `REDIS_URL` | Render env | all services |
| `CLERK_SECRET_KEY` | Render env | control-plane (only if backend API used) |
| `GITHUB_PRIVATE_KEY`, `GITHUB_WEBHOOK_SECRET` | Render env | ingress |
| `FLAGSMITH_ORGANIZATION_TOKEN` | Render env (demo) / DB per integration | orchestrator |
| `RESEND_API_KEY` | Render env | maintenance, control-plane |
| `INTERNAL_SERVICE_SECRET` | Render env | all |
| `ENCRYPTION_KEY` | Render env | orchestrator (decrypt), control-plane (encrypt on write) |
| Flagsmith per-customer token | DB ciphertext | orchestrator |
| Telemetry API keys | DB hash only | telemetry engine |

## Rules

1. Secrets never in git, images, logs, traces, error messages or responses.
2. `.env.example` contains names and placeholders only.
3. Local development uses a `.env` file that is gitignored; production uses provider env.
4. Different secrets per environment; never reuse production values in staging.
5. A secret used by one service is not provisioned to others.
6. Rotation is documented for every secret and tested at least once for the critical ones.
7. Access follows least privilege: the ingress cannot read the database URL? — it can (it writes deliveries), but it cannot read the Flagsmith token.

## Rotation schedule

| Secret | Interval | Trigger |
| --- | --- | --- |
| `INTERNAL_SERVICE_SECRET` | 90 days | staff change |
| `GITHUB_WEBHOOK_SECRET` | 180 days | suspicion |
| `FLAGSMITH_ORGANIZATION_TOKEN` | 180 days | staff change |
| `ENCRYPTION_KEY` | 365 days | required by policy |
| `RESEND_API_KEY` | 180 days | staff change |
| DB password | 180 days | staff change |

## Detection

- CI: gitleaks/trufflehog on commits.
- CI: bundle grep for provider prefixes and 32+ char base64.
- Runtime: log redaction filter.
- Monthly: review env var list for unused or duplicated secrets.

## Compromise playbook

1. Revoke at the provider immediately.
2. Rotate in Render.
3. Invalidate dependent sessions/keys.
4. Review audit logs for use of the compromised credential.
5. Record the incident and add a preventive control.

## Acceptance criteria

- No secret in git history (scanner).
- Each secret has one documented consumer set.
- Rotation performed at least once for internal and webhook secrets.

## Related documents

- [encryption](encryption.md)
- [secure-deployment](secure-deployment.md)
