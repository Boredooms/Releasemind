# Component Architecture

## Purpose

Define the internal layers shared by every service so that code structure is predictable and reusable across the workspace.

## Scope

Layer model, dependency direction, and the components of the release orchestrator as the reference implementation.

## Layering

```mermaid
flowchart TB
  H[HTTP handlers / consumers] --> A[Application services]
  A --> D[Domain model and policy]
  A --> P[Persistence repositories]
  P --> DB[(PostgreSQL)]
  A --> I[Integration clients]
  I --> EXT[External providers]
  H --> O[Observability]
  A --> O
  P --> O
```

Dependency rule: `http → application → domain`; `domain` depends on nothing internal. `infrastructure` implements traits declared by `application`. This is a hexagonal layout expressed as crates (see [crate-architecture](../03-backend/crate-architecture.md)).

## Layer responsibilities

| Layer | Contains | Must not contain |
| --- | --- | --- |
| `http` | Axum routers, extractors, DTOs, error mapping | Business rules, SQL |
| `application` | Use-case services, transaction orchestration, outbox publish | Provider-specific JSON shapes |
| `domain` | Entities, value objects, state machine, guardrail engine, policies | I/O, async runtime |
| `persistence` | SQLx queries, row mapping, repository impls | Business decisions |
| `integrations` | Provider adapters, DTOs, retry/timeout, verification | Cross-provider orchestration |

## Orchestrator components

| Component | Responsibility | Key inputs | Key outputs |
| --- | --- | --- | --- |
| `EventConsumer` | Claim outbox rows, dispatch by `event_type` | outbox rows | handler calls |
| `ReleaseGuard` | Advisory lock per release; load state | `release_id` | locked aggregate |
| `StateMachine` | Validate + apply transition | current status, command | new status or `TransitionError` |
| `RolloutPlanner` | Compute desired state for stage | release, stage, policy | `DesiredState` |
| `ApprovalGate` | Check approval presence/validity/consumption | release, approval rows | authorised bool |
| `GuardrailEvaluator` | Evaluate metrics vs thresholds | window metrics, policy snapshot | `Decision` |
| `FlagProvider` | Provider-agnostic write/read/evaluate | `DesiredState` | `ObservedState` |
| `Verifier` | Compare desired vs observed, run probes | both states | `VerificationResult` |
| `Recorder` | Persist decision, verification, audit, outbox | results | DB rows |

## Command handling contract

```rust
// Illustrative signature (not yet implemented)
async fn handle(&self, cmd: OrchestratorCommand) -> Result<TransitionOutcome, OrchestratorError>;
```

Every command:

1. Acquires the release lock.
2. Re-reads state (never trusts the event payload for state).
3. Checks the command is still applicable (idempotency: if already applied → `Ok(NoOp)`).
4. Computes desired state; validates policy.
5. Performs the external effect if authorised, then verifies.
6. Persists outcome + audit + outbox in one transaction.
7. Releases the lock.

## Cross-cutting components

| Component | Used by | Behaviour |
| --- | --- | --- |
| `Clock` trait | all | injectable for deterministic tests |
| `IdGenerator` | all | UUIDv7 for time-ordered ids |
| `Telemetry` (tracing) | all | span per command, attribute `release_id` |
| `Secrets` | control-plane, ingress, orchestrator | decrypt integration credentials |
| `HttpClient` | integrations | timeout, retry, circuit breaker, OTel |

## Component test seam

Each component is constructible with test doubles:

- `FlagProvider` has a `MockProvider` implementing the same trait with scripted responses (used for 11 of 20 required scenarios).
- `Clock` frozen in unit tests.
- `GuardrailEvaluator` is pure and needs no doubles.

## Dependencies

[crate-architecture](../03-backend/crate-architecture.md).

## Acceptance criteria

- `domain` crate compiles with no async and no database dependency.
- Every component in the table has a unit test module.
- Provider JSON never appears outside `crates/integrations`.

## Related documents

- [service-boundaries](service-boundaries.md)
- [release-orchestrator-service](../03-backend/release-orchestrator-service.md)
- [concurrency-model](../03-backend/concurrency-model.md)
