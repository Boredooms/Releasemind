# Aggregation Windows

## Purpose

Define window boundaries, closing, late data and recomputation.

## Scope

`telemetry_windows` lifecycle.

## Boundaries

| Property | Rule |
| --- | --- |
| Origin | `rollout_stages.window_started_at` |
| Length | stage `window_seconds` or release default (60–86 400 s) |
| Alignment | contiguous from origin, not wall-clock aligned |
| Count | `floor((now − origin) / length)`; the current window is `open` |

## Close process

```mermaid
stateDiagram-v2
  [*] --> open
  open --> closing: window_end reached
  closing --> closed: metrics written
  closed --> emitted: outbox
  emitted --> [*]
```

The closer runs every 10 s under a leader lock, closes all windows with `window_end <= now()`, writes the aggregate, and emits `telemetry.window.completed`. Duplicate close is a no-op via the unique `(release_id, stage_id, window_start)`.

## Late data

| Arrival | Handling |
| --- | --- |
| Before close | included |
| After close, before decision consumed | recompute window, supersede previous aggregate |
| After decision created | excluded, counted in `late_events`, no decision change |

Recomputation before consumption emits `telemetry.window.recomputed` (audited, informational).

## Window extension

The operator may extend a stage's window (`PATCH .../window`), up to 3 times, max 3× original length. Extension updates `window_closes_at` and resets the open window boundary. Audited as `stage.window_extended`.

## Gaps

If a window has zero events it is still written with `count_total = 0`, `sufficient = false`, and `decision = null` at creation. The UI renders a gap marker rather than a zero line.

## Failure handling

| Failure | Behaviour |
| --- | --- |
| Closer down | windows close late; alert after 5 min lag |
| DB write failure | retry; window remains `closing` |
| Duplicate emission | consumer dedupes on `(release, stage, window_start)` |

## Testing

- Boundary at exact `window_end` closes once.
- Late event before/after decision follows the table.
- Extension recalculates boundaries.
- Gap windows present in the API response.

## Dependencies

[telemetry-engine-service](../03-backend/telemetry-engine-service.md).

## Acceptance criteria

- Exactly one window row per `(release, stage, window_start)`.
- Gaps visible, never fabricated zeros.
- Closer lag monitored.

## Related documents

- [sample-sufficiency](sample-sufficiency.md)
