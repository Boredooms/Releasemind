# Docker Architecture

## Purpose

Define image structure, build stages and runtime hardening.

## Scope

Backend images and local compose build.

## Images

| Image | Contents | Size target |
| --- | --- | --- |
| `releasemind/control-plane` | one binary | < 120 MB |
| `releasemind/integration-ingress` | one binary | < 120 MB |
| `releasemind/telemetry-engine` | one binary | < 120 MB |
| `releasemind/release-orchestrator` | one binary | < 120 MB |
| `releasemind/maintenance-worker` | one binary | < 120 MB |
| `releasemind/flagsmith-mock` | dev/test only | < 60 MB |

## Multi-stage build

```text
Stage 1 (builder): rust:1.8x-bookworm, cargo chef or cached deps, release build
Stage 2 (runtime): debian:bookworm-slim, ca-certificates, tzdata, nonroot user
```

Rules:

- Build context is the workspace root (shared crates).
- `cargo build --release --locked -p <service>`.
- Strip symbols; keep backtraces via a debug-symbol sidecar only if needed (not in v1).
- No shell tools in the runtime image beyond what the binary needs.
- Run as UID 10001, read-only root filesystem where possible.
- `HEALTHCHECK` is not used (Render health checks are configured at the service level); the binary exposes `/health/*`.

## Environment

| Variable | Default |
| --- | --- |
| `APP_ENV` | `local` |
| `LOG_LEVEL` | `info` |
| `BIND_ADDR` | `0.0.0.0:8080` (workers ignore) |

No secrets baked into layers. Build args are limited to `TARGETARCH`.

## Build caching

CI caches the Cargo registry and `target/` keyed by `Cargo.lock`. A cold build is ~8–12 min; cached ~3 min. Documented because Render builds may be cold.

## Image tagging

`<service>:<git-sha>` plus `:<env>` moving tag. Production references the digest.

## Acceptance criteria

- Images run as non-root.
- No secret in any layer (`docker history` review).
- Size targets met.

## Related documents

- [docker-compose](docker-compose.md)
- [supply-chain-security](../10-security/supply-chain-security.md)
