//! Repository contract (R-St1, D057, D060).

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::run_state::PipelineRunState;
use crate::schema::OutputSchema;
use crate::snapshot::TableSnapshot;
use crate::table::Table;
use crate::value::Value;

/// Errors raised by a repository.
#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    /// Underlying storage failed.
    #[error("storage error: {0}")]
    Storage(String),
    /// The referenced snapshot is unknown.
    #[error("snapshot not found: {0}")]
    SnapshotNotFound(uuid::Uuid),
    /// The referenced run is unknown.
    #[error("run not found: {0}")]
    RunNotFound(uuid::Uuid),
    /// An invariant was violated (e.g. FK).
    #[error("invariant violated: {0}")]
    Invariant(String),
}

/// Comparison operator for a [`Filter`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FilterOp {
    /// `=`.
    Eq,
    /// `!=`.
    Ne,
    /// `<`.
    Lt,
    /// `<=`.
    Le,
    /// `>`.
    Gt,
    /// `>=`.
    Ge,
    /// Text contains.
    Contains,
    /// Text starts with.
    StartsWith,
    /// Text ends with.
    EndsWith,
}

/// A single filter predicate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Filter {
    /// Column name.
    pub column: String,
    /// Operator.
    pub op: FilterOp,
    /// Value.
    pub value: Value,
}

/// A schema + table pair.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResultTable {
    /// Schema.
    pub schema: OutputSchema,
    /// Data.
    pub table: Table,
}

/// The persistence contract (D057, D060).
///
/// Two implementations are planned:
/// - SQLite (`storage::SqliteRepo`, Phase 8)
/// - Test double (`storage::InMemoryRepo`, Phase 8)
#[async_trait]
pub trait Repository: Send + Sync {
    /// Saves a snapshot and its table atomically.
    async fn save_snapshot(
        &self,
        snapshot: &TableSnapshot,
        table: &Table,
    ) -> Result<(), RepositoryError>;

    /// Loads a snapshot's table.
    async fn load_snapshot(
        &self,
        snapshot_id: uuid::Uuid,
    ) -> Result<Option<Table>, RepositoryError>;

    /// Persists a run state (D060).
    ///
    /// - `InMemory` ref: saves snapshot + state atomically; returns a
    ///   state whose `input_snapshot.data_ref` is now `Repository`.
    /// - `Repository` ref: validates snapshot existence (FK) and saves.
    async fn save_run_state(
        &self,
        state: PipelineRunState,
    ) -> Result<PipelineRunState, RepositoryError>;

    /// Loads a run state.
    async fn load_run_state(
        &self,
        run_id: uuid::Uuid,
    ) -> Result<Option<PipelineRunState>, RepositoryError>;
}
