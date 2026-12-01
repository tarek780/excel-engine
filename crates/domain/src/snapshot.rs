//! Snapshot contracts (D050, D054, D057, D059, D060, D064).

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::table::Table;

/// BLAKE3 hash of the input schema (`Blake3Hash([u8; 32])`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Blake3Hash(pub [u8; 32]);

impl From<blake3::Hash> for Blake3Hash {
    fn from(h: blake3::Hash) -> Self {
        Blake3Hash(*h.as_bytes())
    }
}

impl std::fmt::Display for Blake3Hash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for b in &self.0 {
            write!(f, "{:02x}", b)?;
        }
        Ok(())
    }
}

/// A pointer to snapshot data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SnapshotRef {
    /// Stored in the repository.
    Repository {
        /// Snapshot id.
        snapshot_id: uuid::Uuid,
    },
    /// In-memory only.
    InMemory {
        /// The data.
        data: Table,
    },
}

/// Snapshot metadata attached to a run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableSnapshot {
    /// Where the data lives.
    pub data_ref: SnapshotRef,
    /// Number of rows at run start.
    pub row_count: usize,
    /// BLAKE3 hash of the input schema.
    pub input_schema_hash: Blake3Hash,
}

/// Errors raised while loading a snapshot.
#[derive(Debug, thiserror::Error)]
pub enum SnapshotError {
    /// The snapshot id is unknown.
    #[error("snapshot not found: {0}")]
    NotFound(uuid::Uuid),
    /// Underlying storage failed.
    #[error("storage error: {0}")]
    Storage(String),
    /// The stored data does not match the expected schema.
    #[error("schema mismatch")]
    SchemaMismatch,
}

/// Loads `Table` data for a given [`SnapshotRef`] (D064).
///
/// Does **not** persist or manage [`crate::run_state::PipelineRunState`];
/// use [`crate::run_state::CheckpointSink`] for that.
#[async_trait]
pub trait SnapshotLoader: Send + Sync {
    /// Loads the table referenced by `snapshot_ref`.
    async fn load(&self, snapshot_ref: &SnapshotRef) -> Result<Table, SnapshotError>;
}