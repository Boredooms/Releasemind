use thiserror::Error;

#[derive(Debug, Error)]
pub enum RepoError {
    /// Missing or invisible to the tenant. Cross-tenant access is indistinguishable from absence.
    #[error("not found")]
    NotFound,
    #[error("forbidden: requires {0}")]
    Forbidden(&'static str),
    #[error(transparent)]
    InvalidTransition(#[from] domain::TransitionError),
    #[error("conflict: {0}")]
    Conflict(&'static str),
    #[error("precondition failed: {0}")]
    Precondition(&'static str),
    #[error("validation failed: {0}")]
    Validation(String),
    #[error("database error")]
    Db(#[source] sqlx::Error),
}

impl From<sqlx::Error> for RepoError {
    fn from(e: sqlx::Error) -> Self {
        if let Some(db) = e.as_database_error() {
            if db.code().as_deref() == Some("23505") {
                return match db.constraint() {
                    Some("uq_releases_one_open_per_project") => {
                        RepoError::Conflict("release.project_has_open_release")
                    }
                    Some("uq_approvals_one_pending_per_stage") => {
                        RepoError::Conflict("approval.already_pending")
                    }
                    _ => RepoError::Conflict("resource.conflict"),
                };
            }
            if db.code().as_deref() == Some("23503") {
                return RepoError::NotFound;
            }
        }
        RepoError::Db(e)
    }
}

pub type RepoResult<T> = Result<T, RepoError>;
