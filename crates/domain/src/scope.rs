use uuid::Uuid;

/// Proof that a query is tenant-scoped. Repositories take this as their first argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrganizationScope(Uuid);

impl OrganizationScope {
    pub fn new(organization_id: Uuid) -> Self {
        Self(organization_id)
    }
    pub fn id(&self) -> Uuid {
        self.0
    }
}
