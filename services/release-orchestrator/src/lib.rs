//! Release orchestrator: consumes the Postgres outbox and drives provider-side effects.
//!
//! Every handler is idempotent. A delivery is acknowledged only after its effect is committed, so a
//! crash between effect and acknowledgement re-delivers the event and the handler finds nothing left to do.

use domain::OrganizationScope;
use integrations::flagsmith::{FlagProvider, ProviderError};
use persistence::error::RepoError;
use persistence::outbox::{self, Claimed, FailOutcome};
use persistence::rollout;
use sqlx::PgPool;
use std::sync::Arc;
use std::time::Duration;
use uuid::Uuid;

pub const MAX_ATTEMPTS: i32 = 5;
const RETRY_SECONDS: i32 = 30;
const LEASE_SECONDS: i32 = 60;

#[derive(Debug)]
pub enum HandlerError {
    /// Worth retrying later (provider rate limit/outage, database blip).
    Transient(String),
    /// Will not succeed on retry. The stage/release has already been moved to a safe state.
    Permanent(String),
}

impl std::fmt::Display for HandlerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Transient(m) | Self::Permanent(m) => f.write_str(m),
        }
    }
}

impl std::error::Error for HandlerError {}

impl From<RepoError> for HandlerError {
    fn from(e: RepoError) -> Self {
        match e {
            RepoError::Db(_) => Self::Transient(format!("database: {e}")),
            other => Self::Permanent(other.to_string()),
        }
    }
}

/// Chooses the provider for a project. `None` means the project has no stored connection and the
/// orchestrator's configured fallback (the demo organisation token) is used.
#[async_trait::async_trait]
pub trait ProviderResolver: Send + Sync {
    async fn resolve(
        &self,
        scope: OrganizationScope,
        project_id: Uuid,
    ) -> Result<Option<Arc<dyn FlagProvider>>, ProviderError>;
}

/// Unseals the project's stored Flagsmith credential (AES-256-GCM) and builds a client from it.
pub struct StoredCredentials {
    pub pool: PgPool,
    pub secrets: integrations::secrets::SecretBox,
    pub api_url: String,
}

#[async_trait::async_trait]
impl ProviderResolver for StoredCredentials {
    async fn resolve(
        &self,
        scope: OrganizationScope,
        project_id: Uuid,
    ) -> Result<Option<Arc<dyn FlagProvider>>, ProviderError> {
        let Some(cred) =
            persistence::integrations::load_credential(&self.pool, scope, "flagsmith", project_id)
                .await
                .map_err(|_| ProviderError::Transport)?
        else {
            return Ok(None);
        };
        let token = self
            .secrets
            .open(
                cred.id,
                &integrations::secrets::Sealed {
                    ciphertext: cred.ciphertext,
                    nonce: cred.nonce,
                    key_version: cred.key_version,
                },
            )
            .map_err(|_| ProviderError::Unauthorized)?;
        let client = integrations::flagsmith::FlagsmithClient::new(
            integrations::flagsmith::FlagsmithConfig {
                api_url: self.api_url.clone(),
                organisation_key: token,
                timeout: Duration::from_secs(20),
            },
        )?;
        Ok(Some(Arc::new(client)))
    }
}
pub struct Orchestrator<P: FlagProvider + 'static> {
    pool: PgPool,
    provider: Arc<P>,
    resolver: Option<Arc<dyn ProviderResolver>>,
    worker: String,
}

/// What one provider write must achieve, for a stage apply or a rollback.
struct Target {
    release_id: Uuid,
    project_id: Uuid,
    flagsmith_project_id: Option<i64>,
    segment_id: Option<i64>,
    segment_key: Option<String>,
    percentage: i16,
}
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Tick {
    pub claimed: usize,
    pub completed: usize,
    pub retried: usize,
    pub dead_lettered: usize,
    /// GitHub webhook deliveries enriched into release changes this tick.
    pub webhooks: usize,
}

impl<P: FlagProvider + 'static> Orchestrator<P> {
    pub fn new(pool: PgPool, provider: Arc<P>, worker: impl Into<String>) -> Self {
        Self {
            pool,
            provider,
            resolver: None,
            worker: worker.into(),
        }
    }

    /// Prefer a project's own stored connection; fall back to the configured provider when it has none.
    pub fn with_resolver(mut self, resolver: Arc<dyn ProviderResolver>) -> Self {
        self.resolver = Some(resolver);
        self
    }

    /// Claims a batch and handles it. Returns what happened so callers (and tests) can assert on it.
    pub async fn run_once(&self) -> Result<Tick, RepoError> {
        // Notification events belong to the maintenance worker's notifier.
        let batch = persistence::notifications::claim_filtered(
            &self.pool,
            &self.worker,
            20,
            LEASE_SECONDS,
            None,
            Some(persistence::notifications::NOTIFICATION_EVENTS),
        )
        .await?;
        let mut tick = Tick {
            claimed: batch.len(),
            ..Tick::default()
        };
        // Enrichment failures are recorded on the delivery itself and never block outbox handling.
        match persistence::github::claim_deliveries(&self.pool, 10).await {
            Ok(deliveries) => {
                for d in deliveries {
                    match persistence::github::process_delivery(&self.pool, &d).await {
                        Ok(_) => tick.webhooks += 1,
                        Err(e) => {
                            tracing::warn!(delivery = %d.delivery_id, error = %e, "webhook enrichment failed")
                        }
                    }
                }
            }
            Err(e) => tracing::warn!(error = %e, "webhook claim failed"),
        }
        for ev in batch {
            match self.handle(&ev).await {
                Ok(()) => {
                    outbox::complete(&self.pool, ev.id).await?;
                    tick.completed += 1;
                }
                Err(HandlerError::Permanent(m)) => {
                    // Already moved to a safe state; do not retry.
                    tracing::warn!(event = %ev.event_type, error = %m, "event failed permanently");
                    outbox::complete(&self.pool, ev.id).await?;
                    tick.completed += 1;
                }
                Err(HandlerError::Transient(m)) => {
                    match outbox::fail(&self.pool, ev.id, &m, MAX_ATTEMPTS, RETRY_SECONDS).await? {
                        FailOutcome::Retry => tick.retried += 1,
                        FailOutcome::DeadLettered => tick.dead_lettered += 1,
                    }
                }
            }
        }
        Ok(tick)
    }

    async fn handle(&self, ev: &Claimed) -> Result<(), HandlerError> {
        let scope = OrganizationScope::new(ev.organization_id);
        let release_id = ev
            .payload
            .get("release_id")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<Uuid>().ok());
        match (ev.event_type.as_str(), release_id) {
            ("release.analysis.requested", Some(rid)) => {
                match rollout::complete_analysis(&self.pool, scope, rid).await {
                    Ok(_) => Ok(()),
                    // Already analysed (redelivery): nothing left to do.
                    Err(RepoError::Conflict("release.invalid_transition")) => Ok(()),
                    Err(e) => Err(e.into()),
                }
            }
            ("rollout.stage.authorized", Some(rid)) => {
                self.apply_stage(scope, rid, ev.attempts).await
            }
            ("release.rollback.requested", Some(rid)) => {
                self.apply_rollback(scope, rid, ev.attempts).await
            }
            _ => Ok(()),
        }
    }

    async fn apply_stage(
        &self,
        scope: OrganizationScope,
        release_id: Uuid,
        attempts: i16,
    ) -> Result<(), HandlerError> {
        let Some(stage) = rollout::load_authorized_stage(&self.pool, scope, release_id).await?
        else {
            return Ok(()); // already applied, paused or rolled back
        };
        let op = rollout::begin_apply(&self.pool, scope, &stage).await?;
        let target = Target {
            release_id: stage.release_id,
            project_id: stage.project_id,
            flagsmith_project_id: stage.flagsmith_project_id,
            segment_id: stage.segment_id,
            segment_key: stage.segment_key.clone(),
            percentage: stage.percentage,
        };
        match self.write_and_verify(scope, &target).await {
            Ok(observed) => {
                rollout::complete_apply(&self.pool, scope, op, &stage, observed).await?;
                Ok(())
            }
            Err(e) if e.is_retryable() && (attempts as i32) < MAX_ATTEMPTS => {
                Err(HandlerError::Transient(format!("{}: {e}", e.class())))
            }
            Err(e) => {
                // Failures pause the release instead of guessing: exposure stays at the last verified value.
                rollout::fail_apply(&self.pool, scope, op, &stage, e.class(), &e.to_string())
                    .await?;
                Err(HandlerError::Permanent(format!("{}: {e}", e.class())))
            }
        }
    }

    /// T9 → T10/T11: writes the previously verified percentage, reads it back, then records the outcome.
    async fn apply_rollback(
        &self,
        scope: OrganizationScope,
        release_id: Uuid,
        attempts: i16,
    ) -> Result<(), HandlerError> {
        let Some(rb) = rollout::load_rollback(&self.pool, scope, release_id).await? else {
            return Ok(()); // already rolled back or failed (redelivery)
        };
        let target = Target {
            release_id,
            project_id: rb.project_id,
            flagsmith_project_id: rb.flagsmith_project_id,
            segment_id: rb.segment_id,
            segment_key: rb.segment_key.clone(),
            percentage: rb.target_percentage,
        };
        match self.write_and_verify(scope, &target).await {
            Ok(observed) => {
                rollout::complete_rollback(&self.pool, scope, &rb, observed).await?;
                Ok(())
            }
            Err(e) if e.is_retryable() && (attempts as i32) < MAX_ATTEMPTS => {
                Err(HandlerError::Transient(format!("{}: {e}", e.class())))
            }
            Err(e) => {
                rollout::fail_rollback(&self.pool, scope, &rb, e.class(), &e.to_string()).await?;
                Err(HandlerError::Permanent(format!("{}: {e}", e.class())))
            }
        }
    }
    async fn write_and_verify(
        &self,
        scope: OrganizationScope,
        stage: &Target,
    ) -> Result<u8, ProviderError> {
        let provider: Arc<dyn FlagProvider> = match &self.resolver {
            Some(r) => match r.resolve(scope, stage.project_id).await? {
                Some(p) => p,
                None => self.provider.clone(),
            },
            None => self.provider.clone(),
        };
        let project = stage.flagsmith_project_id.ok_or_else(|| {
            ProviderError::InvalidResponse(
                "release.environment_unmapped: project has no flagsmith_project_id".into(),
            )
        })?;
        let segment = match stage.segment_id {
            Some(id) => id,
            None => {
                let name = stage.segment_key.as_deref().ok_or_else(|| {
                    ProviderError::InvalidResponse(
                        "release.feature_required: no segment mapped".into(),
                    )
                })?;
                let id = provider
                    .find_segment_id(project, name)
                    .await?
                    .ok_or(ProviderError::NotFound)?;
                if let Err(e) =
                    rollout::record_segment_id(&self.pool, scope, stage.release_id, id).await
                {
                    tracing::warn!(error = %e, "could not cache segment id");
                }
                id
            }
        };
        let pct = u8::try_from(stage.percentage)
            .map_err(|_| ProviderError::InvalidResponse("percentage out of range".into()))?;
        let out = provider
            .set_segment_percentage(project, segment, pct)
            .await?;
        if !out.verified {
            return Err(ProviderError::VerificationMismatch {
                desired: pct,
                observed: Some(out.observed),
            });
        }
        Ok(out.observed)
    }

    /// Runs until the process stops. `on_tick` is called every iteration (heartbeat hook).
    pub async fn run_forever<F, Fut>(&self, interval: Duration, mut on_tick: F)
    where
        F: FnMut(Result<Tick, RepoError>) -> Fut,
        Fut: std::future::Future<Output = ()>,
    {
        loop {
            let r = self.run_once().await;
            on_tick(r).await;
            tokio::time::sleep(interval).await;
        }
    }
}
