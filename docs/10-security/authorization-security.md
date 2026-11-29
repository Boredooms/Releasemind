# Authorization Security

## Purpose

Define how authorisation is enforced so privilege escalation is impossible.

## Scope

Role checks, resource rules, separation of duties.

## Requirements

| ID | Requirement |
| --- | --- |
| AZ-01 | Every mutating route declares a required permission in code |
| AZ-02 | Permission resolution uses the local `memberships` row only |
| AZ-03 | Resource access requires the resource's `organization_id` to match the caller's scope |
| AZ-04 | Cross-tenant access returns 404, never 403 |
| AZ-05 | Self-approval forbidden unless explicitly enabled per organisation |
| AZ-06 | Last owner cannot be removed or demoted |
| AZ-07 | Kill switch requires `release:kill` + reason |
| AZ-08 | Audit export requires `audit:read` + org setting |
| AZ-09 | Role changes are audited with before/after |
| AZ-10 | No route is protected only by client-side checks |

## Separation of duties

| Duty | Roles |
| --- | --- |
| Request approval | release_manager |
| Decide approval | approver (or admin/owner) |
| Change policy | admin (blocked after release start) |
| Kill switch | admin/approver |

Deliberate conflicts: an admin who both requests and approves is blocked by the self-approval rule, not by role design. Organisations that need dual control enable `allow_self_approval = false` (default) and add a second approver.

## Elevation paths and mitigations

| Path | Mitigation |
| --- | --- |
| Viewer invites themselves as admin | `member:invite` not granted to viewer |
| Developer edits policy | `policy:manage` required |
| Release manager approves own stage | self-approval rule |
| Admin changes thresholds mid-release | snapshot immutability |
| Admin deletes audit | DB grants deny |

## Testing

- Full role × route matrix.
- Self-approval with setting on/off.
- Last-owner removal attempt.
- Policy edit after start.
- 404 vs 403 semantics.

## Dependencies

[authorization-flow](../02-architecture/authorization-flow.md).

## Acceptance criteria

- AZ-01…AZ-10 tested.
- No privileged action available to `developer` or `viewer`.
- Privilege changes audited.

## Related documents

- [tenant-isolation-security](tenant-isolation-security.md)
- [api-authorization](../05-api/api-authorization.md)
