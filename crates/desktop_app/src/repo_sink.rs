//! Repository-backed checkpoint sink (D067).

use std::sync::Arc;

use async_trait::async_trait;
use domain::{CheckpointError, CheckpointSink, PipelineRunState, Repository};
use storage::SqliteRepo;

/// A `CheckpointSink` that writes to a `SqliteRepo`.
pub struct RepoCheckpointSink {
    repo: Arc<SqliteRepo>,
}

impl RepoCheckpointSink {
    /// Creates a sink backed by `repo`.
    pub fn new(repo: Arc<SqliteRepo>) -> Self {
        Self { repo }
    }
}

#[async_trait]
impl CheckpointSink for RepoCheckpointSink {
    async fn on_step_checkpoint(
        &self,
        state: &PipelineRunState,
    ) -> Result<PipelineRunState, CheckpointError> {
        self.repo
            .save_run_state(state.clone())
            .await
            .map_err(|e| CheckpointError::Storage(e.to_string()))
    }
}