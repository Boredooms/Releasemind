# Service-to-Service Security

## Purpose

Define how ReleaseMind services authenticate to each other and what they are allowed to do, without a service mesh or mTLS infrastructure.

## Scope

Internal HTTP and internal-only endpoints. External auth in [authentication-security](../10-security/authentication-security.md).

## Mechanism: HMAC request signing

Every internal request carries:

```text
X-Internal-Timestamp: 1765000000
X-Internal-Service: control-plane
X-Internal-Signature: base64(hmac_sha256(INTERNAL_SERVICE_SECRET, method + "\n" + path + "\n" + timestamp + "\n" + sha256(body)))
```

Receiver rules:

1. Timestamp within ±60 s → else `401 internal.stale_request`.
2. Signature matches (constant time) → else `401 internal.invalid_signature`.
3. Caller service name in allowlist for that route → else `403 internal.forbidden_caller`.

Why HMAC over a bearer token: replay protection and no long-lived credential in transit logs; a captured request is useless after 60 s.

## Route allowlist

| Endpoint | Allowed callers |
| --- | --- |
| `POST /internal/decisions/evaluate` (orchestrator) | control-plane, maintenance-worker |
| `POST /internal/windows/close` (telemetry) | maintenance-worker, tests |
| `GET /internal/releases/{id}/snapshot` (control-plane) | orchestrator, maintenance-worker |
| `GET /health/deep` | monitors only, from allowlisted IPs or with HMAC |

Anything not listed is not routable internally. Internal routes are **not** exposed on public hostnames: they are mounted on a separate router bound to a distinct port, and Render public services only expose the public port. Where the platform exposes a single port, internal routes require HMAC **and** are additionally protected by a network-level shared secret header that is never issued to browsers.

## Secret handling

| Item | Store | Rotation |
| --- | --- | --- |
| `INTERNAL_SERVICE_SECRET` | Render env group | quarterly, dual-accept 24 h |
| Provider tokens | encrypted DB column (integration) | on change |
| Webhook secret | Render env | on suspicion |
| Encryption key | Render env | annual with version |

Dual-accept: during rotation, the receiver accepts signatures from both the old and new secret for 24 h; both are provided via `INTERNAL_SERVICE_SECRET` and `INTERNAL_SERVICE_SECRET_PREVIOUS`.

## Least privilege

| Service | Provider credentials held |
| --- | --- |
| control-plane | Flagsmith read token (for discovery), Resend, Clerk JWKS (public) |
| integration-ingress | GitHub App private key, GitHub webhook secret |
| release-orchestrator | Flagsmith Management token, encryption key (to decrypt integration credential) |
| telemetry-engine | none beyond DB/Redis |
| maintenance-worker | Resend, encryption key |

No service holds a credential it does not need. See [secret-management](../10-security/secret-management.md).

## Data minimisation between services

Internal responses return only what the caller needs:

- Snapshot endpoint returns release, active stage, policy snapshot hash, approval status — not full telemetry rows.
- Telemetry window response excludes raw identities.

## Logging

Internal calls are logged with `caller`, `route`, `status`, `duration_ms`, never with signature or body.

## Threat considerations

| Threat | Control |
| --- | --- |
| Replay of internal call | timestamp window |
| Spoofing caller name | signature covers service name |
| Secret leak via logs | redaction + no body logging |
| Internal route exposed publicly | separate router/port + review checklist |

## Dependencies

[secret-management](../10-security/secret-management.md).

## Acceptance criteria

- Stale timestamp rejected with 401 in tests.
- Signature over body bytes rejects tampered payload.
- Internal route reachable from public host returns 404 in production config test.

## Related documents

- [api-security](../10-security/api-security.md)
- [configuration-management](configuration-management.md)
