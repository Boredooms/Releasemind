# Dependency Security

## Purpose

Define how third-party code is selected, pinned and monitored.

## Scope

Cargo crates, npm packages, Docker base images.

## Policy

| Rule | Detail |
| --- | --- |
| Pin | `Cargo.lock` and `bun.lockb`/`package-lock.json` committed; CI uses frozen installs |
| Review | new Rust crates need a maintainer check (downloads, last release, unsafe usage) |
| Limits | prefer std/tokio/axum; no crate for trivial helpers |
| Licences | allow MIT, Apache-2.0, BSD-3; deny GPL/AGPL without approval |
| Advisories | `cargo audit` and `bun audit` in CI; failures block merge for high/critical |
| Updates | monthly dependency PR; security patches immediately |
| Unsafe | `#![forbid(unsafe_code)]` in first-party crates |

## Frontend

- No dependency added for a component that shadcn can supply as source.
- `postinstall` scripts reviewed; `ignore-scripts` where feasible.
- Lockfile diff review required in PRs (a one-line source change can hide a registry swap).

## Base images

| Image | Rule |
| --- | --- |
| Rust builder | pinned minor tag + digest |
| Runtime | `debian:bookworm-slim` pinned digest, non-root user, no shell needed at runtime |
| Frontend build | Vercel-managed images |

## Detection pipeline

```mermaid
flowchart LR
  A[Push] --> B[Lockfile check]
  B --> C[cargo audit / bun audit]
  C --> D[Licence check]
  D --> E[Secret scan]
  E --> F[Merge gate]
```

## Response

| Severity | SLA |
| --- | --- |
| Critical (exploitable, reachable) | patch or mitigate within 24 h |
| High | 7 days |
| Medium | 30 days |
| Low | next cycle |

If no patch exists: document the exposure, add compensating controls, record in [risk-register](../15-implementation/risk-register.md).

## Testing

- CI fails on a seeded vulnerable lockfile.
- Licence check rejects a GPL crate (fixture).
- `cargo deny` configuration validated.

## Acceptance criteria

- Audits run on every PR and nightly.
- No unpinned dependency in production artifacts.
- Remediation SLAs recorded per finding.

## Related documents

- [supply-chain-security](supply-chain-security.md)
- [github-actions-ci](../12-deployment/github-actions-ci.md)
