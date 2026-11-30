<div align="center">

# ReleaseMind

**Ship features in stages. Let live telemetry decide when to go further, and roll back the moment it says no.**

Release intelligence and progressive delivery on top of [Flagsmith](https://flagsmith.com).

[![CI](https://github.com/Boredooms/Releasemind/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Boredooms/Releasemind/actions/workflows/ci.yml)
[![Live app](https://img.shields.io/badge/live-releasemind.vercel.app-000000?logo=vercel&logoColor=white)](https://releasemind.vercel.app)
[![API](https://img.shields.io/badge/api-Render-46E3B7?logo=render&logoColor=white)](https://releasemind-api.onrender.com/health/ready)
[![License](https://img.shields.io/badge/license-proprietary-lightgrey)](#license)

[![Rust](https://img.shields.io/badge/Rust-1.100-000000?logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Axum](https://img.shields.io/badge/Axum-0.8-000000)](https://github.com/tokio-rs/axum)
[![React](https://img.shields.io/badge/React-19-149ECA?logo=react&logoColor=white)](https://react.dev)
[![TypeScript](https://img.shields.io/badge/TypeScript-6-3178C6?logo=typescript&logoColor=white)](https://www.typescriptlang.org)
[![Vite](https://img.shields.io/badge/Vite-8-646CFF?logo=vite&logoColor=white)](https://vite.dev)
[![Tailwind](https://img.shields.io/badge/Tailwind-v4-06B6D4?logo=tailwindcss&logoColor=white)](https://tailwindcss.com)
[![PostgreSQL](https://img.shields.io/badge/PostgreSQL-Supabase-3FCF8E?logo=supabase&logoColor=white)](https://supabase.com)
[![Redis](https://img.shields.io/badge/Redis-Upstash-00E9A3?logo=upstash&logoColor=white)](https://upstash.com)
[![Clerk](https://img.shields.io/badge/auth-Clerk-6C47FF?logo=clerk&logoColor=white)](https://clerk.com)
[![Flagsmith](https://img.shields.io/badge/flags-Flagsmith-1B1B1F)](https://flagsmith.com)

[**Open the app**](https://releasemind.vercel.app) · [How it works](#how-a-release-works) · [Architecture](#architecture) · [Run it locally](#run-it-locally) · [Docs](docs/README.md)

</div>

---

## Why ReleaseMind

Feature flags make a rollout *possible*. They don't tell you whether the 5 % you just exposed is quietly failing payments. ReleaseMind closes that loop:

| Without it | With ReleaseMind |
| --- | --- |
| Someone bumps a percentage in a dashboard and watches graphs | Every stage is a planned step with thresholds set before the release starts |
| "Looks fine" is the gate | A scored 300-second window of real telemetry is the gate |
| The flag change is assumed to have worked | Every write to Flagsmith is read back and verified before the stage counts |
| Rollback is a scramble | One click returns to the last verified stage, with the reason recorded |
| History lives in Slack | Every transition is in an append-only audit trail |

## Features

- **Staged rollouts.** 1 → 5 → 10 → 25 → 50 → 100 %, one active stage at a time, one open release per project.
- **Guardrails on live data.** Payment failure rate, error rate, P95 latency (nearest-rank) and a minimum sample count, scored per window. Missing or stale data is `unknown`, never "healthy".
- **Verified provider writes.** ReleaseMind writes the Flagsmith segment split, reads it back, and only then activates the stage.
- **Approvals.** A `pass` asks a person to approve the next stage, with an email through Resend and delivery tracking. Approvals expire after 24 hours.
- **Automatic blocks and incidents.** A regression pauses the release, opens an incident and points at the check that tripped.
- **Rollback and autopsy.** Roll back to a verified stage, then read what happened, window by window.
- **Telemetry API.** Project API keys, a batch ingest endpoint, per-key rate limits and identity hashing (raw identities are never stored).
- **GitHub App.** Signed webhooks link pull requests and CI status to the release they ship in.
- **AI, kept advisory.** NVIDIA-hosted models summarise release risk and can draft a code change. A person reviews the diff and opens the pull request; AI never approves a rollout and ReleaseMind never merges.
- **Multi-tenant by design.** Every query is scoped to an organisation; cross-tenant access returns 404.

## How a release works

```mermaid
sequenceDiagram
  autonumber
  actor You
  participant RM as ReleaseMind
  participant FS as Flagsmith
  participant App as Your service
  You->>RM: Create release (feature, segment, thresholds)
  You->>RM: Start
  RM->>FS: Set split to 1 %
  RM->>FS: Read back
  FS-->>RM: 1 % confirmed
  App->>RM: Telemetry events (API key)
  RM->>RM: Score the 300 s window
  alt pass
    RM->>You: Approval request (email)
    You->>RM: Approve
    RM->>FS: Set 5 %, read back
  else block
    RM->>RM: Pause and open an incident
    You->>RM: Roll back
    RM->>FS: Restore last verified split, read back
  end
```

The canonical example in the docs and tests is **PayFlow** shipping *Payment Engine V2* (`release_payment_v2` / `payment_v2_canary`). A healthy window is 1 000 samples at 0.8 % failures and P95 280 ms. The regression window is 2.4 % failures and P95 620 ms, which trips the 1.5 % payment-failure and 500 ms latency limits.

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
  api -.->|advisory only| ai[NVIDIA]
```

| Service | Responsibility |
| --- | --- |
| `control-plane` | Product API: organisations, projects, releases, approvals, integrations, AI summaries and AI-assisted pull requests |
| `telemetry-engine` | API-key ingest (`/api/v1/telemetry/events`, `/batches`), rate limits, window closing and decisions |
| `release-orchestrator` | Outbox relay: applies stage changes and rollbacks in Flagsmith and verifies them |
| `maintenance-worker` | Approval expiry, approval emails and delivery tracking |
| `releasemind-ingress` | GitHub webhook receiver, in [Boredooms/releasemind-ingress](https://github.com/Boredooms/releasemind-ingress) |

**Ground rules the code enforces**

- PostgreSQL is the source of truth. Each transition writes its audit record and its outbox row in the same transaction.
- No stage advances without a fresh `pass` and a verified read-back from Flagsmith.
- Thresholds can't be loosened after a release starts.
- Synthetic traffic is refused in production decisions.
- Redis is only for rate limits and short-lived coordination. The job queue is the Postgres outbox.

## Tech stack

| Layer | Choice |
| --- | --- |
| Backend | Rust, Tokio, Axum, SQLx, rustls |
| Frontend | React 19, TypeScript, Vite, Tailwind v4, TanStack Query, Motion, GSAP |
| Data | PostgreSQL on Supabase, Redis on Upstash |
| Identity | Clerk (JWT verified against JWKS) |
| Providers | Flagsmith, GitHub App, Resend, NVIDIA API Catalog |
| Observability | OpenTelemetry logs to Better Stack, heartbeats for the workers |
| Hosting | Render (Docker) for the backend, Vercel for the web app |
| Quality | `cargo clippy -D warnings`, `cargo deny`, Vitest, Playwright, GitHub Actions |

## Repository layout

```text
.
├── services/            control-plane, telemetry-engine, release-orchestrator, maintenance-worker
├── crates/              domain, application, policy-engine, persistence, api, auth,
│                        integrations, events, observability, config, testing
├── migrations/          SQLx migrations 0001–0015 (embedded in the binaries)
├── apps/web/            React app, Vitest unit tests, Playwright end-to-end tests
├── docs/                323-file specification: product, architecture, API, database,
│                        security, testing, deployment, operations, 29 ADRs
├── Dockerfile           one image for every backend binary
├── render.yaml          Render blueprint
└── .github/workflows/   CI
```

## Run it locally

You need Rust stable (1.100+), [Bun](https://bun.sh) and Docker.

```bash
git clone https://github.com/Boredooms/Releasemind.git && cd Releasemind
cp .env.example .env                       # fill in your own values; .env is gitignored
docker compose up -d                       # PostgreSQL + Redis for the test suite
cargo run -p releasemind-persistence --bin migrate

cargo run -p control-plane                 # :8080
cargo run -p release-orchestrator          # :8082
cargo run -p telemetry-engine              # :8083
cargo run -p maintenance-worker            # :8084

cd apps/web && bun install && bun run dev  # http://localhost:5173
```

Every integration is real. If a credential is missing, that adapter is disabled and the screen names the variable it needs; nothing falls back to mock data. The variables are listed in [render-environment-variables](docs/12-deployment/render-environment-variables.md) and [vercel-environment-variables](docs/12-deployment/vercel-environment-variables.md).

### Send telemetry from your service

```bash
curl -X POST https://releasemind-telemetry.onrender.com/api/v1/telemetry/batches \
  -H "Authorization: Bearer <project-api-key>" \
  -H "Content-Type: application/json" \
  -d '{"events":[{
        "event_id":"0192f0a0-0000-7000-8000-000000000001",
        "event_type":"payment.completed",
        "release_id":"<release-id>",
        "identity_id":"user_42",
        "variant":"treatment",
        "latency_ms":212,
        "success":true,
        "occurred_at":"2026-11-30T10:00:00Z",
        "source":"application"
      }]}'
```

Create the key in **Settings → API keys**. It is shown once.

## Testing

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace                     # uses TEST_DATABASE_URL (docker compose)
cargo deny check

cd apps/web
bun run typecheck && bun run lint && bun run test --run
bun run e2e                                # public pages
bun run e2e:live                           # Clerk test user and live providers
```

The live suite also runs against the deployed stack:

```bash
E2E_BASE_URL=https://releasemind.vercel.app \
E2E_API_BASE_URL=https://releasemind-api.onrender.com \
E2E_TELEMETRY_URL=https://releasemind-telemetry.onrender.com \
bun run e2e:live
```

`release-flow.spec.ts` drives a whole release through the UI in about 13 minutes: create, analyse, start at 1 % with read-back, healthy window, approval email delivered, approve, 5 % with read-back, regression, block, incident, rollback with read-back, autopsy. Against a deployed stack it sends its windows through the public ingest API, just as your service would.

CI runs the Rust checks, `cargo deny`, the frontend checks and the public Playwright suite on every push.

## Deployment

| Component | Where |
| --- | --- |
| Web app | [releasemind.vercel.app](https://releasemind.vercel.app) (Vercel, root `apps/web`) |
| control-plane | [releasemind-api.onrender.com](https://releasemind-api.onrender.com/health/ready) |
| telemetry-engine | [releasemind-telemetry.onrender.com](https://releasemind-telemetry.onrender.com/health/ready) |
| release-orchestrator | [releasemind-orchestrator.onrender.com](https://releasemind-orchestrator.onrender.com/health/ready) |
| maintenance-worker | [releasemind-maintenance.onrender.com](https://releasemind-maintenance.onrender.com/health/ready) |
| GitHub webhooks | [releasemind-ingress.onrender.com](https://releasemind-ingress.onrender.com/health/ready) |

A push to `main` redeploys all four Render services from one image and rebuilds the web app. Secrets live only in the providers. To check the hosted schema without changing it:

```bash
cargo run -p releasemind-persistence --bin migrate -- --check
```

> The backend runs on Render's free plan, so services sleep when idle and the first request after a pause takes about a minute. While a release is active or work is queued, the services keep each other awake ([ADR-029](docs/adr/adr-029-render-free-plan-topology.md)).

## Documentation

The `docs/` folder is the full specification the code was built from:

- [Product scope](docs/01-product/product-scope.md) and the [milestone plan](docs/15-implementation/milestone-plan.md)
- [Service boundaries](docs/02-architecture/service-boundaries.md) and the [API overview](docs/05-api/api-overview.md)
- [Release state machine](docs/08-release-management/release-state-machine.md) and [metric calculation](docs/09-observability/metric-calculation.md)
- [Architecture decision records](docs/adr/README.md)
- [Failure runbooks](docs/14-operations/failure-runbooks.md) and the [technical debt register](docs/15-implementation/technical-debt-register.md)

## Roadmap

- [x] Staged rollouts with verified Flagsmith read-back
- [x] Telemetry ingest, windows, guardrail decisions
- [x] Approvals with email, incidents, rollback, autopsy
- [x] GitHub App and AI-assisted pull requests
- [x] Deployed on Render and Vercel with CI
- [ ] Experiments (treatment vs control comparison)
- [ ] Release memory (similar past releases and what happened)
- [ ] Production Clerk instance and paid always-on workers

## License

Proprietary. All rights reserved. The source is published for review; no licence to use, copy or distribute it is granted.

<div align="center">
<sub>Built with Rust and React. Flags by Flagsmith, data by Supabase.</sub>
</div>
