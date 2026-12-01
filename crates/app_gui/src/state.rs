//! UI state.

use std::fmt;
use std::path::PathBuf;

use serde::Serialize;

/// Which screen is visible.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// Import.
    Import,
    /// Builder.
    Builder,
    /// Run.
    Run,
}

/// A column discovered in the uploaded file.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ColumnInfo {
    /// 0-based index.
    pub index: usize,
    /// Display name.
    pub name: String,
    /// Inferred type name.
    pub data_type: String,
}

/// Supported operation kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpKind {
    /// Sum of values.
    Sum,
    /// Count.
    Count,
    /// Min.
    Min,
    /// Max.
    Max,
    /// Average.
    Average,
    /// A + B.
    Add,
    /// A - B.
    Subtract,
    /// A * B.
    Multiply,
    /// A / B.
    Divide,
    /// A & B.
    Concat,
}
impl fmt::Display for OpKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Sum => "Sum",
            Self::Count => "Count",
            Self::Min => "Min",
            Self::Max => "Max",
            Self::Average => "Average",
            Self::Add => "Add (+)",
            Self::Subtract => "Subtract (-)",
            Self::Multiply => "Multiply (*)",
            Self::Divide => "Divide (/)",
            Self::Concat => "Concat (&)",
        };
        write!(f, "{}", label)
    }
}
impl OpKind {
    /// All variants in display order.
    pub fn all() -> &'static [OpKind] {
        &[
            OpKind::Sum,
            OpKind::Count,
            OpKind::Min,
            OpKind::Max,
            OpKind::Average,
            OpKind::Add,
            OpKind::Subtract,
            OpKind::Multiply,
            OpKind::Divide,
            OpKind::Concat,
        ]
    }

    /// Function id used by `transform_engine`.
    pub fn function_id(&self) -> &'static str {
        match self {
            OpKind::Sum => "builtin.sum",
            OpKind::Count => "builtin.count",
            OpKind::Min => "builtin.min",
            OpKind::Max => "builtin.max",
            OpKind::Average => "builtin.average",
            OpKind::Add => "builtin.add",
            OpKind::Subtract => "builtin.subtract",
            OpKind::Multiply => "builtin.multiply",
            OpKind::Divide => "builtin.divide",
            OpKind::Concat => "builtin.concat",
        }
    }

    /// Display label.
    pub fn label(&self) -> &'static str {
        match self {
            OpKind::Sum => "Sum",
            OpKind::Count => "Count",
            OpKind::Min => "Min",
            OpKind::Max => "Max",
            OpKind::Average => "Average",
            OpKind::Add => "Add (A+B)",
            OpKind::Subtract => "Subtract (A-B)",
            OpKind::Multiply => "Multiply (A*B)",
            OpKind::Divide => "Divide (A/B)",
            OpKind::Concat => "Concat (A&B)",
        }
    }

    /// How many input columns this op needs.
    pub fn arity(&self) -> usize {
        match self {
            OpKind::Sum | OpKind::Count | OpKind::Min | OpKind::Max | OpKind::Average => 1,
            _ => 2,
        }
    }
}

/// One operation in the builder.
#[derive(Debug, Clone)]
pub struct OperationSpec {
    /// Selected column indices (in order).
    pub columns: Vec<usize>,
    /// Selected operation.
    pub kind: OpKind,
    /// Output column name.
    pub output_name: String,
}

impl OperationSpec {
    /// Creates an empty op with default kind.
    pub fn new(kind: OpKind) -> Self {
        Self {
            columns: Vec::new(),
            kind,
            output_name: String::new(),
        }
    }
}

/// Summary of a run.
#[derive(Debug, Clone)]
pub struct WorkflowSummary {
    /// Number of output rows.
    pub rows_out: usize,
    /// Number of errors.
    pub errors: usize,
    /// Number of unsupported items.
    pub unsupported: usize,
    /// Completion label.
    pub completion: String,
    /// Per-step descriptions.
    pub step_outputs: Vec<String>,
    /// Output path.
    pub output_path: PathBuf,
}
