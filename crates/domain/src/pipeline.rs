//! Pipeline definition and execution scope.
//!
//! Lives in `domain` (D034). Execution lives in `transform_engine`.

use serde::{Deserialize, Serialize};

use crate::function::FunctionId;
use crate::value::Value;

/// A complete pipeline definition.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PipelineDefinition {
    /// Stable identifier.
    pub pipeline_id: uuid::Uuid,
    /// Version (D049).
    pub version: u32,
    /// Steps, in order.
    pub steps: Vec<PipelineStep>,
}

/// A single pipeline step.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PipelineStep {
    /// Stable identifier (unique within the pipeline).
    pub step_id: uuid::Uuid,
    /// Function to invoke.
    pub function_id: FunctionId,
    /// Inputs, in the function's declared order.
    pub inputs: Vec<StepInput>,
}

/// Where a step input comes from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum StepInput {
    /// Column read from the current table.
    ColumnRef(crate::schema::ColumnRef),
    /// Output of a previous step.
    StepResult(uuid::Uuid),
    /// Constant literal.
    Literal(Value),
}

/// Shape of a step's output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StepOutput {
    /// Scalar.
    Scalar,
    /// Row.
    Row,
    /// Column.
    Column,
    /// Table.
    Table,
}

/// Scope of a step's execution (D041).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ExecutionScope {
    /// Runs once without a table context.
    Scalar,
    /// Runs once per input row.
    PerRow,
    /// Runs once per input column.
    PerColumn,
    /// Runs once on the whole table.
    WholeTable,
}