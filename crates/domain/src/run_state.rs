//! Run-state and checkpoint contracts (D056, D058, D063, D066–D073).

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::function::FunctionId;
use crate::snapshot::TableSnapshot;
use crate::table::{Row, Table};
use crate::value::Value;

/// Status of a single step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StepStatus {
    /// Not yet executed.
    NotStarted,
    /// Currently executing.
    Running,
    /// Completed successfully.
    Completed,
    /// Failed.
    Failed,
    /// Skipped.
    Skipped,
}

/// A single step's output value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum StepOutputValue {
    /// Scalar.
    Scalar(Value),
    /// Row.
    Row(Row),
    /// Column.
    Column(Vec<Value>),
    /// Table.
    Table(Table),
}

/// A step error.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepError {
    /// Function that produced the error.
    pub function_id: FunctionId,
    /// Human-readable message.
    pub message: String,
    /// Input values at failure time.
    pub inputs: Vec<Value>,
}

/// Per-step state.
///
/// Note: `last_updated` is **not** here; it belongs to
/// [`PipelineRunState`] only (v3.1.26).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepState {
    /// 0-based index within the pipeline.
    pub step_index: usize,
    /// Matches `PipelineStep.step_id`.
    pub step_id: uuid::Uuid,
    /// Current status.
    pub status: StepStatus,
    /// Outputs produced (if `Completed`).
    pub outputs: Vec<StepOutputValue>,
    /// Error (if `Failed`).
    pub error: Option<StepError>,
}

/// Full state of a pipeline run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PipelineRunState {
    /// Run identity (D058).
    pub run_id: uuid::Uuid,
    /// Pipeline identity.
    pub pipeline_id: uuid::Uuid,
    /// Pipeline version (D049).
    pub pipeline_version: u32,
    /// Input snapshot metadata.
    pub input_snapshot: TableSnapshot,
    /// Per-step state, in order.
    pub step_states: Vec<StepState>,
    /// Run start time.
    pub started_at: DateTime<Utc>,
    /// Last update time. Owned by `PipelineRunState` only.
    pub last_updated: DateTime<Utc>,
}

/// Resume policy options (D063).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ResumeOptions {
    /// Whether to re-execute `Failed` steps.
    pub retry_failed: bool,
    /// Whether to re-execute `Skipped` steps.
    pub retry_skipped: bool,
}

/// Result of a checkpoint call.
#[derive(Debug, thiserror::Error)]
pub enum CheckpointError {
    /// The sink operation failed.
    #[error("checkpoint storage error: {0}")]
    Storage(String),
    /// The returned state violates validation rules (D069).
    #[error("checkpoint validation error: {0}")]
    Validation(ValidationFailure),
}

/// Specific validation failures (D069).
#[derive(Debug, thiserror::Error)]
pub enum ValidationFailure {
    /// A protected field was modified.
    #[error("protected field modified: {field}")]
    ProtectedFieldModified {
        /// Field name.
        field: String,
    },
    /// Invalid `data_ref` transition.
    #[error("invalid data_ref transition: {from} -> {to}")]
    InvalidDataRefTransition {
        /// Previous form.
        from: String,
        /// Attempted form.
        to: String,
    },
    /// Invalid `last_updated`.
    #[error("invalid last_updated: {value} ({reason})")]
    InvalidLastUpdated {
        /// The offending timestamp.
        value: DateTime<Utc>,
        /// Why it was rejected.
        reason: String,
    },
}

/// Persists [`PipelineRunState`] durably (D069).
///
/// The returned state must match the input in all fields except
/// `input_snapshot.data_ref` and `last_updated`.
#[async_trait]
pub trait CheckpointSink: Send + Sync {
    /// Persists `state` and returns the canonical version.
    async fn on_step_checkpoint(
        &self,
        state: &PipelineRunState,
    ) -> Result<PipelineRunState, CheckpointError>;
}
