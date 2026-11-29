//! Flagsmith Management API adapter.
//!
//! Verified live on 2026-11-29 against `https://api.flagsmith.com/api/v1` with an organisation
//! API key (see `docs/07-integrations/flagsmith-verification.md`):
//!
//! * Authentication is `Authorization: Api-Key <organisation key>` (the doc draft said `Token`;
//!   `Token` is for user tokens).
//! * Lists are paged objects `{count,next,previous,results}`.
//! * A segment's percentage lives in a `PERCENTAGE_SPLIT` condition (`property: null`, `value: "N"`).
//! * `PATCH /projects/{p}/segments/{id}/` with `{"rules": <rules read moments ago, ids included>}`
//!   updates the split in place and keeps rule/condition ids stable.
//! * Environments with v2 versioning reject `POST /features/featurestates/`; overrides are created
//!   through environment feature versions (`provision` is intentionally not part of the rollout path).

mod client;
mod error;
mod provision;
mod types;

pub use client::{FlagsmithClient, FlagsmithConfig};
pub use error::ProviderError;
pub use types::{
    Environment, Feature, FeatureState, Project, ProvisionReport, SegmentView, WriteOutcome,
};

use async_trait::async_trait;

/// The seam the orchestrator depends on. Tests substitute fakes for this trait; production code
/// only ever receives [`FlagsmithClient`].
#[async_trait]
pub trait FlagProvider: Send + Sync {
    async fn read_segment(
        &self,
        project_id: i64,
        segment_id: i64,
    ) -> Result<SegmentView, ProviderError>;
    /// Resolves a segment by exact name within the project.
    async fn find_segment_id(
        &self,
        project_id: i64,
        name: &str,
    ) -> Result<Option<i64>, ProviderError>;
    /// Writes the split, then reads back. `Ok` implies the provider state was verified equal.
    async fn set_segment_percentage(
        &self,
        project_id: i64,
        segment_id: i64,
        percentage: u8,
    ) -> Result<WriteOutcome, ProviderError>;
}

#[async_trait]
impl FlagProvider for FlagsmithClient {
    async fn read_segment(
        &self,
        project_id: i64,
        segment_id: i64,
    ) -> Result<SegmentView, ProviderError> {
        FlagsmithClient::read_segment(self, project_id, segment_id).await
    }
    async fn find_segment_id(
        &self,
        project_id: i64,
        name: &str,
    ) -> Result<Option<i64>, ProviderError> {
        Ok(self
            .list_segments(project_id)
            .await?
            .into_iter()
            .find(|s| s.name == name)
            .map(|s| s.id))
    }
    async fn set_segment_percentage(
        &self,
        project_id: i64,
        segment_id: i64,
        percentage: u8,
    ) -> Result<WriteOutcome, ProviderError> {
        FlagsmithClient::set_segment_percentage(self, project_id, segment_id, percentage).await
    }
}
