//! In-memory snapshot loader.

use async_trait::async_trait;
use domain::{SnapshotError, SnapshotLoader, SnapshotRef, Table};

/// Loads snapshots that are already in memory.
///
/// Rejects [`SnapshotRef::Repository`] with `SchemaMismatch` (D064).
pub struct InMemorySnapshotLoader;

#[async_trait]
impl SnapshotLoader for InMemorySnapshotLoader {
    async fn load(&self, snapshot_ref: &SnapshotRef) -> Result<Table, SnapshotError> {
        match snapshot_ref {
            SnapshotRef::InMemory { data } => Ok(data.clone()),
            SnapshotRef::Repository { .. } => Err(SnapshotError::SchemaMismatch),
        }
    }
}
