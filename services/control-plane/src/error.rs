use auth::AuthError;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use persistence::error::RepoError;
use serde_json::{json, Value};

#[derive(Debug)]
pub struct ApiError {
    pub status: StatusCode,
    pub code: String,
    pub message: String,
    pub details: Vec<Value>,
    pub retryable: bool,
}

impl ApiError {
    pub fn new(status: StatusCode, code: &str, message: &str) -> Self {
        Self {
            status,
            code: code.into(),
            message: message.into(),
            details: vec![],
            retryable: false,
        }
    }
    pub fn not_found() -> Self {
        Self::new(
            StatusCode::NOT_FOUND,
            "resource.not_found",
            "Resource not found.",
        )
    }
    pub fn validation(field: &str, issue: &str) -> Self {
        let mut e = Self::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation.failed",
            "Request validation failed.",
        );
        e.details.push(json!({ "field": field, "issue": issue }));
        e
    }
    pub fn forbidden(permission: &str) -> Self {
        let mut e = Self::new(
            StatusCode::FORBIDDEN,
            "authz.forbidden",
            "Your role does not allow this action.",
        );
        e.details
            .push(json!({ "field": "permission", "issue": permission }));
        e
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = json!({ "error": {
            "code": self.code, "message": self.message, "details": self.details,
            "request_id": uuid::Uuid::now_v7().to_string(), "retryable": self.retryable } });
        (self.status, Json(body)).into_response()
    }
}

impl From<AuthError> for ApiError {
    fn from(e: AuthError) -> Self {
        let status = StatusCode::from_u16(e.http_status()).unwrap_or(StatusCode::UNAUTHORIZED);
        let mut a = ApiError::new(status, e.code(), "Authentication failed.");
        a.retryable = matches!(e, AuthError::JwksUnavailable);
        a
    }
}

impl From<RepoError> for ApiError {
    fn from(e: RepoError) -> Self {
        match e {
            RepoError::NotFound => ApiError::not_found(),
            RepoError::Forbidden(p) if p == "approval.self_approval_forbidden" => ApiError::new(
                StatusCode::FORBIDDEN,
                p,
                "The requester cannot approve their own request.",
            ),
            RepoError::Forbidden(p) => ApiError::forbidden(p),
            RepoError::InvalidTransition(t) => ApiError::new(
                StatusCode::CONFLICT,
                "release.invalid_transition",
                &format!("Release cannot do that from '{}'.", t.from.as_str()),
            ),
            RepoError::Conflict(c) => ApiError::new(
                StatusCode::CONFLICT,
                c,
                "The request conflicts with current state.",
            ),
            RepoError::Precondition("release.feature_required") => ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "release.feature_required",
                "Map at least one feature before starting.",
            ),
            RepoError::Precondition(c) => ApiError::new(
                StatusCode::CONFLICT,
                c,
                "A required precondition is not met.",
            ),
            RepoError::Validation(m) => {
                let (code, msg) = match m.split_once(": ") {
                    Some((c, rest)) if c.contains('.') && !c.contains(' ') => {
                        (c.to_string(), rest.to_string())
                    }
                    _ => ("validation.failed".to_string(), m),
                };
                ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, &code, &msg)
            }
            RepoError::Db(err) => {
                tracing::error!(error = %err, "database error");
                ApiError::new(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal.error",
                    "Internal error.",
                )
            }
        }
    }
}
