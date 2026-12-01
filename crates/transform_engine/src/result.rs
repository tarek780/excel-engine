//! Run results.

use domain::{FunctionId, OutputSchema, PipelineRunState, StepError, Table};

/// A function that could not be executed.
#[derive(Debug, Clone)]
pub struct UnsupportedFunction {
    /// Function id.
    pub function_id: FunctionId,
    /// Reason.
    pub reason: String,
}

/// How a run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunCompletion {
    /// All steps succeeded.
    Completed,
    /// At least one step failed ordinarily.
    PartiallyCompleted,
    /// A step failed catastrophically.
    Aborted,
}

/// Result of a pipeline run.
#[derive(Debug, Clone)]
pub struct PipelineRunResult {
    /// Full run state.
    pub state: PipelineRunState,
    /// Last durable checkpoint (7B: always `None`).
    pub last_durable_checkpoint: Option<PipelineRunState>,
    /// Derived output schema.
    pub output_schema: OutputSchema,
    /// Last valid table (if any).
    pub result_table: Option<Table>,
    /// Unsupported functions encountered.
    pub unsupported: Vec<UnsupportedFunction>,
    /// Step errors.
    pub errors: Vec<StepError>,
    /// Completion status.
    pub completion: RunCompletion,
}
