/** Reference matrix from docs/02-architecture/authorization-flow.md (enforced server-side; this is display only). */
export const ROLES = ['owner', 'admin', 'release_manager', 'approver', 'developer', 'viewer'] as const

export const MATRIX: [permission: string, roles: (typeof ROLES)[number][]][] = [
  ['org:read', ['owner', 'admin', 'release_manager', 'approver', 'developer', 'viewer']],
  ['org:update', ['owner', 'admin']],
  ['org:delete', ['owner']],
  ['member:invite', ['owner', 'admin']],
  ['project:create', ['owner', 'admin']],
  ['project:read', ['owner', 'admin', 'release_manager', 'approver', 'developer', 'viewer']],
  ['integration:manage', ['owner', 'admin']],
  ['apikey:manage', ['owner', 'admin']],
  ['release:create', ['owner', 'admin', 'release_manager']],
  ['release:read', ['owner', 'admin', 'release_manager', 'approver', 'developer', 'viewer']],
  ['release:start', ['owner', 'admin', 'release_manager']],
  ['release:advance', ['owner', 'admin', 'release_manager']],
  ['release:pause', ['owner', 'admin', 'release_manager', 'approver']],
  ['release:resume', ['owner', 'admin', 'release_manager', 'approver']],
  ['release:rollback', ['owner', 'admin', 'release_manager']],
  ['release:kill', ['owner', 'admin', 'approver']],
  ['approval:request', ['owner', 'admin', 'release_manager']],
  ['approval:decide', ['owner', 'admin', 'approver']],
  ['policy:manage', ['owner', 'admin']],
  ['audit:read', ['owner', 'admin', 'release_manager', 'approver', 'viewer']],
]
