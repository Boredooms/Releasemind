//! Role and permission matrix from docs/02-architecture/authorization-flow.md.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Owner,
    Admin,
    ReleaseManager,
    Approver,
    Developer,
    Viewer,
}

impl Role {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "owner" => Self::Owner,
            "admin" => Self::Admin,
            "release_manager" => Self::ReleaseManager,
            "approver" => Self::Approver,
            "developer" => Self::Developer,
            "viewer" => Self::Viewer,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Admin => "admin",
            Self::ReleaseManager => "release_manager",
            Self::Approver => "approver",
            Self::Developer => "developer",
            Self::Viewer => "viewer",
        }
    }
    pub fn permissions(self) -> Vec<&'static str> {
        Permission::ALL
            .into_iter()
            .filter(|p| self.can(*p))
            .map(Permission::name)
            .collect()
    }
    pub fn can(self, p: Permission) -> bool {
        use Permission::*;
        use Role::*;
        match (self, p) {
            (Owner, OrgDelete) => true,
            (_, OrgDelete) => false,
            (Owner | Admin, _) => true,
            (_, OrgRead | ProjectRead | ReleaseRead) => true,
            (
                ReleaseManager,
                ReleaseCreate | ReleaseStart | ReleaseAdvance | ReleasePause | ReleaseResume
                | ReleaseRollback | ApprovalRequest | AuditRead,
            ) => true,
            (Approver, ReleasePause | ReleaseResume | ReleaseKill | ApprovalDecide | AuditRead) => {
                true
            }
            (Viewer, AuditRead) => true,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Permission {
    OrgRead,
    OrgUpdate,
    OrgDelete,
    MemberInvite,
    MemberUpdateRole,
    MemberRemove,
    ProjectCreate,
    ProjectRead,
    ProjectUpdate,
    ProjectDelete,
    IntegrationManage,
    ApikeyManage,
    ReleaseCreate,
    ReleaseRead,
    ReleaseStart,
    ReleaseAdvance,
    ReleasePause,
    ReleaseResume,
    ReleaseRollback,
    ReleaseKill,
    ApprovalRequest,
    ApprovalDecide,
    PolicyManage,
    AuditRead,
}

impl Permission {
    pub const ALL: [Permission; 24] = {
        use Permission::*;
        [
            OrgRead,
            OrgUpdate,
            OrgDelete,
            MemberInvite,
            MemberUpdateRole,
            MemberRemove,
            ProjectCreate,
            ProjectRead,
            ProjectUpdate,
            ProjectDelete,
            IntegrationManage,
            ApikeyManage,
            ReleaseCreate,
            ReleaseRead,
            ReleaseStart,
            ReleaseAdvance,
            ReleasePause,
            ReleaseResume,
            ReleaseRollback,
            ReleaseKill,
            ApprovalRequest,
            ApprovalDecide,
            PolicyManage,
            AuditRead,
        ]
    };

    pub fn name(self) -> &'static str {
        use Permission::*;
        match self {
            OrgRead => "org:read",
            OrgUpdate => "org:update",
            OrgDelete => "org:delete",
            MemberInvite => "member:invite",
            MemberUpdateRole => "member:update_role",
            MemberRemove => "member:remove",
            ProjectCreate => "project:create",
            ProjectRead => "project:read",
            ProjectUpdate => "project:update",
            ProjectDelete => "project:delete",
            IntegrationManage => "integration:manage",
            ApikeyManage => "apikey:manage",
            ReleaseCreate => "release:create",
            ReleaseRead => "release:read",
            ReleaseStart => "release:start",
            ReleaseAdvance => "release:advance",
            ReleasePause => "release:pause",
            ReleaseResume => "release:resume",
            ReleaseRollback => "release:rollback",
            ReleaseKill => "release:kill",
            ApprovalRequest => "approval:request",
            ApprovalDecide => "approval:decide",
            PolicyManage => "policy:manage",
            AuditRead => "audit:read",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Permission::*;

    #[test]
    fn matrix_matches_spec_samples() {
        assert!(Role::Owner.can(OrgDelete));
        assert!(!Role::Admin.can(OrgDelete));
        assert!(Role::ReleaseManager.can(ReleaseStart));
        assert!(!Role::ReleaseManager.can(ApprovalDecide));
        assert!(Role::Approver.can(ApprovalDecide));
        assert!(Role::Approver.can(ReleaseKill));
        assert!(!Role::ReleaseManager.can(ReleaseKill));
        assert!(!Role::Approver.can(ReleaseStart));
        assert!(Role::Viewer.can(AuditRead));
        assert!(!Role::Developer.can(AuditRead));
        assert!(!Role::Viewer.can(ReleaseCreate));
        assert!(Role::Developer.can(ReleaseRead));
        assert!(!Role::Developer.can(ReleaseCreate));
    }

    #[test]
    fn role_roundtrip() {
        for r in [
            Role::Owner,
            Role::Admin,
            Role::ReleaseManager,
            Role::Approver,
            Role::Developer,
            Role::Viewer,
        ] {
            assert_eq!(Role::parse(r.as_str()), Some(r));
        }
        assert_eq!(Role::parse("root"), None);
    }
}
