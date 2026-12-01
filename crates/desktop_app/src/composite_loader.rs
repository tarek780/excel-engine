//! Composite snapshot loader (D054).

use std::sync::Arc;

use async_trait::async_trait;
use domain::{SnapshotError, SnapshotLoader, SnapshotRef, Table};
use storage::{RepositorySnapshotLoader, SqliteRepo};
use transform_engine::InMemorySnapshotLoader;

/// Dispatches to either the in-memory or repository loader.
pub struct CompositeSnapshotLoader {
    memory: InMemorySnapshotLoader,
    repository: RepositorySnapshotLoader,
}

impl CompositeSnapshotLoader {
    /// Creates a composite loader.
    pub fn new(repo: Arc<SqliteRepo>) -> Self {
        Self {
            memory: InMemorySnapshotLoader,
            repository: RepositorySnapshotLoader::new(repo),
        }
    }
}

#[async_trait]
impl SnapshotLoader for CompositeSnapshotLoader {
    async fn load(&self, snapshot_ref: &SnapshotRef) -> Result<Table, SnapshotError> {
        match snapshot_ref {
            SnapshotRef::InMemory { .. } => self.memory.load(snapshot_ref).await,
            SnapshotRef::Repository { .. } => self.repository.load(snapshot_ref).await,
        }
    }
}