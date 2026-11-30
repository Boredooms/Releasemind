# ReleaseMind

Release intelligence and progressive delivery for teams that already use [Flagsmith](https://flagsmith.com).

Flagsmith owns feature state and targeting. ReleaseMind owns everything around it: the release plan, staged exposure (1 → 5 → 10 → 25 → 50 → 100 %), guardrail decisions on live telemetry, human approvals, verified provider read-back, rollback, incidents and an append-only audit trail.

**Live:** [releasemind.vercel.app](https://releasemind.vercel.app)

## How a release works

1. A release targets one Flagsmith feature and segment, for example `release_payment_v2` / `payment_v2_canary`.
2. **Start** writes the 1 % split to Flagsmith, reads it back, and only then marks the stage active.
3. Your application sends telemetry to the ingest API with a project API key. Every 300 s window is scored against the release's thresholds (failure rate, error rate, P95 latency, minimum samples).
4. A `pass` asks for approval (email through Resend). Approving advances to the next stage, again with read-back.
5. A `block` pauses the release and opens an incident. Rollback returns to the last verified stage.
6. Missing or stale telemetry is `unknown`, never healthy. AI summaries are advisory and never authorise a rollout.

## Architecture

```mermaid
flowchart LR
  web[Web app<br/>React + Vite] -->|Clerk session| api[control-plane]
  sdk[Your service] -->|API key| tel[telemetry-engine]
  gh[GitHub App] -->|signed webhooks| ing[releasemind-ingress]
  api --> db[(PostgreSQL<br/>Supabase)]
  tel --> db
  ing --> db
  db -->|transactional outbox| orch[release-orchestrator]
  db --> maint[maintenance-worker]
  orch -->|write + read back| fs[Flagsmith]
  maint -->|approval email| rs[Resend]
  api -.->|advisory| ai[NVIDIA]
```

| Service | Responsibility |
| --- | --- |
| `control-plane` | Product API: organisations, projects, releases, approvals, integrations, AI summaries and AI-assisted pull requests |
| `telemetry-engine` | API-key ingest (`/api/v1/telemetry/events`, `/batches`), rate limiting, window closing and decisions |
| `release-orchestrator` | Outbox relay: applies stage changes and rollbacks in Flagsmith and verifies them |
| `maintenance-worker` | Approval expiry, approval emails and delivery tracking, housekeeping |
| `releasemind-ingress` | GitHub webhook receiver, deployed from [Boredooms/releasemind-ingress](https://github.com/Boredooms/releasemind-ingress) |

PostgreSQL is the source of truth. Every state transition writes its audit record and its outbox row in the same transaction. Redis (Upstash) is used only for rate limits and short-lived coordination.

## Repository layout

| Path | Contents |
| --- | --- |
| `services/` | The Rust services above (`integration-ingress` here is not deployed; see ADR-025) |
| `crates/` | Shared crates: `domain`, `application`, `policy-engine`, `persistence`, `api`, `auth`, `integrations`, `events`, `observability`, `config`, `testing` |
| `migrations/` | SQLx migrations `0001`–`0015`, embedded in the binaries |
| `apps/web/` | React 19, TypeScript, Vite, Tailwind v4, Clerk; Vitest and Playwright tests |
| `docs/` | The full specification: product, architecture, API, database, operations and 29 ADRs ([index](docs/README.md)) |
| `Dockerfile`, `render.yaml` | One backend image and the Render blueprint |
| `apps/web/vercel.json` | Vercel build and SPA routing |

## Run locally

Requirements: Rust stable (1.100+), [Bun](https://bun.sh), Docker (for the test database).

```bash
cp .env.example .env              # fill in real values; .env is gitignored
docker compose up -d              # local PostgreSQL and Redis for tests
cargo run -p releasemind-persistence --bin migrate
cargo run -p control-plane        # :8080; also release-orchestrator, telemetry-engine, maintenance-worker
cd apps/web && bun install && bun run dev   # http://localhost:5173
```

Every integration is real. A missing credential disables the adapter and the screen names the variable it needs; nothing falls back to mock data. Variables are documented in [render-environment-variables](docs/12-deployment/render-environment-variables.md) and [vercel-environment-variables](docs/12-deployment/vercel-environment-variables.md).

## Tests

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace                       # needs TEST_DATABASE_URL (docker compose)
cargo deny check

cd apps/web
bun run typecheck && bun run lint && bun run test --run
bun run e2e                                  # public pages
bun run e2e:live                             # Clerk test user, live providers
```

The live Playwright suite runs against a deployed stack too:

```bash
E2E_BASE_URL=https://releasemind.vercel.app \
E2E_API_BASE_URL=https://releasemind-api.onrender.com \
E2E_TELEMETRY_URL=https://releasemind-telemetry.onrender.com \
bun run e2e:live
```

`release-flow.spec.ts` drives a full release through the UI (about 15 minutes, 300 s windows). Locally it uses the development-only synthetic generator; against a deployed stack it sends the same canonical windows through the public ingest API with a project API key. `ai-change.spec.ts` opens a real pull request on the connected repository.

CI (`.github/workflows/ci.yml`) runs the Rust checks, `cargo deny`, the frontend checks and the public Playwright project on every push.

## Deployment

| Component | URL |
| --- | --- |
| Web app (Vercel) | https://releasemind.vercel.app |
| control-plane | https://releasemind-api.onrender.com |
| telemetry-engine | https://releasemind-telemetry.onrender.com |
| release-orchestrator (health only) | https://releasemind-orchestrator.onrender.com |
| maintenance-worker (health only) | https://releasemind-maintenance.onrender.com |
| GitHub webhooks | https://releasemind-ingress.onrender.com |

A push to `main` redeploys every Render service from the same image and rebuilds the Vercel project. Each service answers `/health/live` and `/health/ready`. Configuration values live only in the providers.

The Render workspace is on the free plan, so every process is a web service and services sleep when idle. They wake each other while a release is active or outbox work is pending ([ADR-029](docs/adr/adr-029-render-free-plan-topology.md)). Runtime connections use the Supabase session pooler.

Check the hosted schema without changing it:

```bash
cargo run -p releasemind-persistence --bin migrate -- --check
```

## Status

Implemented, tested and deployed: the release flow end to end (create, analyse, staged rollout with Flagsmith read-back, approvals and approval email, guardrail block, incident, rollback, autopsy), telemetry ingest and API keys, the GitHub App connection, and AI-assisted pull requests. The Experiments and Release memory screens are not built yet and say so on screen. Accepted shortcuts are tracked in the [technical debt register](docs/15-implementation/technical-debt-register.md).
