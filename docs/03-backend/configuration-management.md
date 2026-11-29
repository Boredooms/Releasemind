# Configuration Management

## Purpose

Define how configuration is loaded, typed, validated and kept consistent across services and environments.

## Scope

Runtime configuration for Rust services. Frontend build-time env in [vercel-environment-variables](../12-deployment/vercel-environment-variables.md). Full variable table in [render-environment-variables](../12-deployment/render-environment-variables.md).

## Precedence

```text
1. Process environment (highest)
2. .env file (local only, never in containers)
3. config/<service>.toml defaults (non-secret)
4. Compiled defaults (lowest)
```

Secrets are always environment variables; never files in the image.

## Typed config structs

Each service owns a struct in `crates/config`:

```rust
pub struct ControlPlaneConfig {
    pub app_env: AppEnv,
    pub database: DatabaseConfig,
    pub redis: Option<RedisConfig>,
    pub clerk: ClerkConfig,
    pub flagsmith: FlagsmithConfig,
    pub resend: ResendConfig,
    pub internal: InternalAuthConfig,
    pub otel: OtelConfig,
    pub http: HttpConfig,
}
```

Rules:

- `from_env() -> Result<Self, ConfigError>` fails fast with the **name** of the missing variable, never its value.
- Validation: URLs parse, numbers in range, durations positive, required secrets non-empty and ≥ 32 bytes.
- `Debug` is manually implemented to redact secrets.

## Validation examples

| Field | Rule | Failure |
| --- | --- | --- |
| `DATABASE_URL` | `postgres://` scheme; `sslmode` present in non-local | `config.invalid_database_url` |
| `REDIS_URL` | `rediss://` in non-local | `config.insecure_redis` |
| `CLERK_ISSUER` | https URL matching `CLERK_JWKS_URL` host | `config.issuer_mismatch` |
| `ENCRYPTION_KEY` | base64, 32 bytes | `config.invalid_encryption_key` |
| `LOG_LEVEL` | trace/debug/info/warn/error | `config.invalid_log_level` |
| `APP_ENV` | local/staging/production | `config.invalid_env` |

## Environment awareness

| Setting | local | staging | production |
| --- | --- | --- | --- |
| TLS to DB/Redis required | no | yes | yes |
| Synthetic telemetry allowed in decisions | yes | yes | **no** |
| Debug routes enabled | yes | no | no |
| OTel sampling | 100 % | 50 % | 10 % (errors always) |

Enforced in code via `AppEnv` guards, not only documentation.

## Rotation

| Secret | Rotation | Service restart needed |
| --- | --- | --- |
| `INTERNAL_SERVICE_SECRET` | quarterly, dual-accept 24 h | no (if dual-accept implemented) |
| `GITHUB_WEBHOOK_SECRET` | on suspicion, dual-accept | no |
| `ENCRYPTION_KEY` | annual, new `key_version` | yes |
| `FLAGSMITH_ORGANIZATION_TOKEN` | on staff change | no (env reload on deploy) |
| `RESEND_API_KEY` | on staff change | no |

Procedure documented in [integration-secret-management](../07-integrations/integration-secret-management.md).

## Local development

`docker-compose.yml` provides Postgres and Redis; `.env.example` lists required names with placeholders. `make dev` copies `.env.example` → `.env` if absent and refuses to start if placeholders remain.

## Config drift detection

At boot, each service logs a fingerprint: `config_fingerprint = sha256(sorted names + non-secret values)`. A mismatch between services in the same environment is a deployment error flagged in the release checklist.

## Dependencies

[env variables list](../12-deployment/render-environment-variables.md).

## Acceptance criteria

- A missing required variable prevents startup with a clear message.
- No secret is printed by `Debug` or logs (test asserting redaction).
- Production refuses `source=synthetic` guardrail evidence.

## Related documents

- [integration-secret-management](../07-integrations/integration-secret-management.md)
- [secret-management](../10-security/secret-management.md)
