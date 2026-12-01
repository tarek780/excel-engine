//! `SnapshotLoader` for repository-backed snapshots.

use std::sync::Arc;

use async_trait::async_trait;
use domain::{Repository, SnapshotError, SnapshotLoader, SnapshotRef, Table};

use crate::repo::SqliteRepo;

/// Loads `Repository` snapshots.
///
/// Rejects `InMemory` with `SchemaMismatch` (D064).
pub struct RepositorySnapshotLoader {
    repo: Arc<SqliteRepo>,
}

impl RepositorySnapshotLoader {
    /// Creates a loader backed by `repo`.
    pub fn new(repo: Arc<SqliteRepo>) -> Self {
        Self { repo }
    }
}

#[async_trait]
impl SnapshotLoader for RepositorySnapshotLoader {
    async fn load(&self, snapshot_ref: &SnapshotRef) -> Result<Table, SnapshotError> {
        match snapshot_ref {
            SnapshotRef::Repository { snapshot_id } => {
                match self.repo.load_snapshot(*snapshot_id).await {
                    Ok(Some(t)) => Ok(t),
                    Ok(None) => Err(SnapshotError::NotFound(*snapshot_id)),
                    Err(e) => Err(SnapshotError::Storage(e.to_string())),
                }
            }
            SnapshotRef::InMemory { .. } => Err(SnapshotError::SchemaMismatch),
        }
    }
}