# ReleaseMind

Release intelligence and progressive delivery. Flagsmith owns feature state; ReleaseMind owns the release lifecycle, guardrails, approvals, verification and audit history.

The specification lives in [`docs/`](docs/README.md). The implementation follows `docs/15-implementation/milestone-plan.md`.

## Layout

| Path | Contents |
| --- | --- |
| `services/` | `control-plane` (management API), `integration-ingress`, `release-orchestrator`, `telemetry-engine`, `maintenance-worker` |
| `crates/` | shared Rust crates: `domain`, `application`, `api`, `persistence`, `events`, `auth`, `integrations`, `policy-engine`, `observability`, `config`, `testing` |
| `migrations/` | SQLx migrations 0001-0007 |
| `apps/web/` | React + TypeScript + Vite frontend |

## Run locally

```bash
cp .env.example .env        # fill in real values; .env is gitignored
cargo run -p releasemind-persistence --bin migrate
cargo run -p control-plane
cd apps/web && bun install && bun run dev
```

## Verify

```bash
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
cd apps/web && bun run typecheck && bun run lint && bun run test --run
```

The Rust integration tests need a PostgreSQL reachable at `TEST_DATABASE_URL`.

## Status

M0-M2 are implemented and tested. M3-M7 (provider adapters, telemetry pipeline, deployment) are in progress. See `docs/15-implementation/milestone-plan.md`.
