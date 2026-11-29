# Agent Guidelines by Discipline

## Purpose

Give each discipline the specific rules and anti-patterns its agent needs.

## Scope

Six disciplines.

## Rust / backend

Follow: [rust-coding-standards](../03-backend/rust-coding-standards.md), [error-handling](../03-backend/error-handling.md).

| Do | Don't |
| --- | --- |
| Return typed errors with stable codes | `unwrap()` on external input |
| Take `OrganizationScope` in repositories | write a query without tenant scope |
| Use `sqlx::query!` with bound params | build SQL strings |
| Keep handlers thin | put business rules in handlers |
| Add tracing spans for new operations | log payloads |

## Frontend

Follow: [frontend-architecture](../04-frontend/frontend-architecture.md), [design-tokens](../04-frontend/design-tokens.md).

| Do | Don't |
| --- | --- |
| Use semantic tokens and existing primitives | add hex colours or gradients |
| Model server state with TanStack Query | copy server state into Zustand |
| Handle loading/empty/error/unknown states | render `0` for missing data |
| Use `aria-live` for decisions | rely on colour alone |

## Database

Follow: [database-conventions](../06-database/database-conventions.md).

| Do | Don't |
| --- | --- |
| Expand-only migrations (add, backfill, then constrain) | drop columns in the same deploy |
| Add the RLS policy with the table | rely on app filtering only |
| Index the documented query patterns | add speculative indexes |

## Integration

Follow: [integrations-overview](../07-integrations/integrations-overview.md).

| Do | Don't |
| --- | --- |
| Isolate provider paths in one adapter | scatter URLs across services |
| Verify after write | assume success from 200 |
| Classify errors (retryable/permanent) | retry 401 forever |

## Deployment

Follow: [deployment-overview](../12-deployment/deployment-overview.md).

| Do | Don't |
| --- | --- |
| Change env via the dashboard and update the table | hardcode values |
| Verify health after deploy | assume a green build is a working system |

## Documentation

Follow: [documentation-standards](../00-governance/documentation-standards.md).

| Do | Don't |
| --- | --- |
| Keep terms matching the glossary | introduce synonyms |
| Update links when renaming | leave dangling references |
| Mark unverified claims | state provider facts as certainties |

## Acceptance criteria

- Each discipline's do/don't list is reflected in review checklists.
- Agents cite the governing doc in their handoff.

## Related documents

- [agent-workflow](agent-workflow.md)
