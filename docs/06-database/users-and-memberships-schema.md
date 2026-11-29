# Users and Memberships Schema

## Purpose

Define operator identity, role grants and invitations.

## Scope

`users`, `memberships`, `membership_invitations`.

## users

```sql
CREATE TABLE users (
  id            uuid PRIMARY KEY,
  external_id   text NOT NULL UNIQUE,          -- Clerk `sub`
  email         text NOT NULL,
  name          text,
  avatar_url    text,
  last_seen_at  timestamptz,
  created_at    timestamptz NOT NULL DEFAULT now(),
  updated_at    timestamptz NOT NULL DEFAULT now(),
  deleted_at    timestamptz
);
CREATE INDEX idx_users_email ON users (lower(email));
```

`users` is **not** tenant-scoped: one operator may belong to several organisations. `external_id` is the only join to Clerk.

## memberships

```sql
CREATE TABLE memberships (
  id              uuid PRIMARY KEY,
  organization_id uuid NOT NULL REFERENCES organizations(id) ON DELETE RESTRICT,
  user_id         uuid NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
  role            text NOT NULL CHECK (role IN
                    ('owner','admin','release_manager','approver','developer','viewer')),
  invited_by      uuid REFERENCES users(id),
  created_at      timestamptz NOT NULL DEFAULT now(),
  updated_at      timestamptz NOT NULL DEFAULT now(),
  UNIQUE (organization_id, user_id)
);
CREATE INDEX idx_memberships_user ON memberships (user_id);
CREATE INDEX idx_memberships_org_role ON memberships (organization_id, role);
CREATE UNIQUE INDEX uq_memberships_one_owner
  ON memberships (organization_id) WHERE role = 'owner';
```

`uq_memberships_one_owner` enforces a **single owner per org** in v1 (simplifies "last owner" logic). Transferring ownership is a single transaction that demotes the current owner to `admin` and promotes the target.

## membership_invitations

```sql
CREATE TABLE membership_invitations (
  id              uuid PRIMARY KEY,
  organization_id uuid NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
  email           text NOT NULL,
  role            text NOT NULL CHECK (role IN
                    ('admin','release_manager','approver','developer','viewer')),
  token_hash      text NOT NULL UNIQUE,        -- sha256 of the emailed token
  invited_by      uuid NOT NULL REFERENCES users(id),
  expires_at      timestamptz NOT NULL,
  accepted_at     timestamptz,
  accepted_by     uuid REFERENCES users(id),
  created_at      timestamptz NOT NULL DEFAULT now(),
  UNIQUE (organization_id, email)
);
CREATE INDEX idx_invitations_expiry ON membership_invitations (expires_at)
  WHERE accepted_at IS NULL;
```

Rules:

- Token is 32 random bytes, base64url, shown once in the email; only the hash is stored.
- Accepting creates the membership, marks `accepted_at`, and is idempotent per token.
- Only one pending invitation per email per org; re-inviting rotates the token and resets expiry.
- `role` cannot be `owner` by invitation.

## Access patterns

| Query | Path |
| --- | --- |
| Resolve user by Clerk sub | `users.external_id` unique |
| Memberships for user | `idx_memberships_user` |
| Members of org (team page) | `memberships` by org + join users |
| Approval candidate list | `memberships` where role in (`owner`,`admin`,`approver`) |
| Pending invites | `membership_invitations` where `accepted_at IS NULL` |

## Retention

- `users`: retained while any membership exists; soft deleted otherwise; hard delete after 90 days (audit retains the id reference as text).
- `membership_invitations`: purged 30 days after expiry.

## Security considerations

- Email changes come from Clerk; ReleaseMind does not accept an email change from the client.
- Invitation tokens are single-use and expire in 7 days.
- Removing a membership does not delete audit history; audit references `user_id`.

## Testing considerations

- Second invitation to same email replaces the token (old token invalid).
- Accepting with an expired token returns `410 invitation.expired`.
- One-owner constraint enforced (inserting a second owner fails).

## Acceptance criteria

- Role enum matches [project-terminology](../00-governance/project-terminology.md).
- Membership removal takes effect on the next request.
- Token hashes are the only stored form.

## Related documents

- [authorization-flow](../02-architecture/authorization-flow.md)
- [organisations-schema](organisations-schema.md)
