use std::time::Duration;

/// Provider failure classes (docs/07-integrations/flagsmith-management-api.md, "Response handling").
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ProviderError {
    /// 401/403: mark the integration `invalid_credentials`; never retried.
    #[error("flagsmith rejected the credentials")]
    Unauthorized,
    /// 404: resource removed externally; handled as drift.
    #[error("flagsmith resource not found")]
    NotFound,
    /// 409: re-read before deciding whether to retry.
    #[error("flagsmith reported a conflict")]
    Conflict,
    /// 429: requeue after `retry_after`.
    #[error("flagsmith rate limited the request")]
    RateLimited { retry_after: Option<Duration> },
    /// 5xx: retry with jitter.
    #[error("flagsmith unavailable (status {0})")]
    Unavailable(u16),
    /// A timeout leaves the write outcome unknown: reconcile by reading before any retry.
    #[error("flagsmith request timed out; outcome unknown, reconcile before retrying")]
    Timeout,
    /// Connection-level failure before any response.
    #[error("flagsmith transport error")]
    Transport,
    /// The response did not have the documented shape (names the offending field path).
    #[error("flagsmith response invalid: {0}")]
    InvalidResponse(String),
    /// The write was accepted but the read-back did not match. The release must pause.
    #[error("verification mismatch: desired {desired}%, observed {observed:?}")]
    VerificationMismatch { desired: u8, observed: Option<u8> },
}

impl ProviderError {
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            Self::RateLimited { .. } | Self::Unavailable(_) | Self::Transport
        )
    }

    /// Stable machine class stored in `integrations.last_error_class`.
    pub fn class(&self) -> &'static str {
        match self {
            Self::Unauthorized => "invalid_credentials",
            Self::NotFound => "not_found",
            Self::Conflict => "conflict",
            Self::RateLimited { .. } => "rate_limited",
            Self::Unavailable(_) => "unavailable",
            Self::Timeout => "timeout",
            Self::Transport => "unreachable",
            Self::InvalidResponse(_) => "invalid_response",
            Self::VerificationMismatch { .. } => "verification_mismatch",
        }
    }
}
