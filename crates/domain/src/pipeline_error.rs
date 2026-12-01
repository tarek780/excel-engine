//! Top-level pipeline error (ARCHITECTURE §10).

use thiserror::Error;

use crate::function::FunctionId;
use crate::run_state::CheckpointError;
use crate::snapshot::SnapshotError;

/// Errors raised by `PipelineExecutor` before or during a run.
#[derive(Debug, Error)]
pub enum PipelineError {
    /// The pipeline definition is invalid.
    #[error("invalid pipeline: {0}")]
    InvalidPipeline(String),

    /// A referenced function is unknown.
    #[error("unknown function: {0}")]
    UnknownFunction(FunctionId),

    /// The state's pipeline version does not match.
    #[error("pipeline version mismatch: expected {expected}, got {got}")]
    VersionMismatch {
        /// Expected version (from the definition).
        expected: u32,
        /// Version stored in the state.
        got: u32,
    },

    /// The input snapshot could not be loaded.
    #[error("snapshot unavailable: {0}")]
    SnapshotUnavailable(#[from] SnapshotError),

    /// A checkpoint call failed on the normal path (D071).
    #[error("checkpoint failed: {0}")]
    CheckpointFailed(#[from] CheckpointError),
}
