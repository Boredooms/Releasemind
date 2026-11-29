# Incident Management

## Purpose

Define the operational incident lifecycle beyond the initial response steps.

## Scope

Platform incidents and customer-facing release incidents.

## Two kinds of incident

| Kind | Owner | Record |
| --- | --- | --- |
| Platform incident | ReleaseMind operators | ops log |
| Release incident | the customer's team, aided by the product | `incidents` table + autopsy |

A platform incident that affects many customers' releases links to each affected release incident so the causal chain is traceable.

## Lifecycle

| Phase | Output |
| --- | --- |
| Detect | alert or report, severity assigned |
| Triage | affected surface, customer impact, lead named |
| Mitigate | runbook applied; state stabilised |
| Communicate | initial, updates at a stated cadence, resolution |
| Review | blameless post-incident within 5 business days |
| Improve | action items with owners and dates |

## Severity and communication

| Sev | Customer comms | Cadence |
| --- | --- | --- |
| SEV1 | in-app banner + email to affected orgs | every 30 min |
| SEV2 | in-app banner | every 2 h |
| SEV3 | none (fixed quietly) | — |

## Post-incident template

`symptom → impact → timeline → root cause → what worked → what failed → actions (owner, date) → doc updates`.

## Metrics

MTTD (detection), MTTR (mitigation), repeat-incident rate, action-item completion. Reviewed monthly; MTTR targets are not promised externally.

## Common root causes (from the design)

| Cause | Prevention |
| --- | --- |
| Provider outage treated as success | verification-before-applied |
| Stuck outbox unnoticed | lag alert |
| Threshold drift | snapshot immutability |
| Secret rotation forgotten | calendar + rotation doc |
| Single instance restart mid-command | reconciliation on start |

## Acceptance criteria

- Every SEV1/2 has a review within 5 days.
- Actions tracked to completion.
- Runbooks updated from each incident.

## Related documents

- [monitoring-runbooks](monitoring-runbooks.md)
- [incident-response](../09-observability/incident-response.md)
