# ADR-023: NVIDIA API Catalog adapter for advisory insights

## Status
Accepted — 2026-11-29.

## Context
[ADR-020](adr-020-ai-analysis-boundaries.md) allows AI only as advisory analysis. The platform now has a real model provider (NVIDIA API Catalog, OpenAI-compatible) and needs usage visibility per organisation.

## Decision
- One adapter, `integrations::nvidia`, calls `POST {NVIDIA_API_URL}/chat/completions` with a bearer key. `NVIDIA_API_KEY` is required for the feature; without it the endpoint answers `503 ai.not_configured` naming the variable.
- The model sees aggregates only: release name, status, verified exposure, thresholds and recent decision results. No identities, event rows, credentials or user free text.
- Responses are labelled `ai_generated: true, advisory_only: true`. No code path connects model output to a release transition, an approval or a provider write.
- The catalogue models are reasoning models and may spend the whole token budget on reasoning, returning `content: null`. The adapter reports that as `EmptyOutput`, never as text, and the endpoint retries once with a larger budget.
- Every call is recorded in `ai_usage` (tenant-scoped, append-only): model, token counts, latency, status and error class. `GET /api/v1/ai/usage` returns totals, per-model and per-day figures.

## Rationale
Usage metering makes cost and failure visible. Keeping the prompt to aggregates keeps customer data out of a third party.

## Consequences
| Positive | Negative |
| --- | --- |
| Operators get a plain-language summary of evidence | each insight costs tokens and several seconds |
| No new authority for AI | model answers can still be wrong; the UI says so |

## Related
- [ADR-020](adr-020-ai-analysis-boundaries.md)
- [ADR-022](adr-022-flagsmith-connection-flow.md)