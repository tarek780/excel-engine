//! Function contracts.
//!
//! Lives in `domain` (D021) so `transform_engine`, `schema_engine`,
//! and `app_gui` can all reference function metadata without
//! depending on each other.

use serde::{Deserialize, Serialize};

use crate::value::DataType;

/// Stable identifier for a function (e.g. `"builtin.sum"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FunctionId(pub String);

impl std::fmt::Display for FunctionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Function category (D022, D041).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FunctionCategory {
    /// Operates on a single value.
    Scalar,
    /// Operates on a single row.
    Row,
    /// Aggregates a column or table into a single value.
    Aggregate,
    /// Produces a new table.
    TableOperation,
}

/// A named, typed input parameter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputSpec {
    /// Parameter name.
    pub name: String,
    /// Expected input type.
    pub data_type: DataType,
    /// Whether the parameter is required.
    pub required: bool,
}

/// Shape of a function's output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OutputShape {
    /// A single value.
    Scalar,
    /// A single row.
    Row,
    /// A column of values.
    Column,
    /// A table.
    Table,
}

/// Output specification for a function.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OutputSpec {
    /// Shape.
    pub shape: OutputShape,
    /// Type, when `shape != Table`.
    pub data_type: Option<DataType>,
    /// Schema, required when `shape == Table` (D042).
    pub table_schema: Option<TableSchemaSpec>,
}

/// A source for a single output column.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum OutputColumnSource {
    /// Constant column with a fixed type.
    Fixed,
    /// Mirrors the input at the given index.
    InputColumn(usize),
    /// Computed by the function.
    Derived,
}

/// One column in a `TableSchemaSpec`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OutputColumnSpec {
    /// Column name.
    pub name: String,
    /// Column type.
    pub data_type: DataType,
    /// Where the column comes from.
    pub source: OutputColumnSource,
}

/// Schema declared by a `TableOperation` (D042, D052).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableSchemaSpec {
    /// Declared columns.
    pub columns: Vec<OutputColumnSpec>,
}

impl TableSchemaSpec {
    /// Resolves a list of unique column names (D052, Phase 7).
    ///
    /// Returns `Err` if the spec has duplicate names.
    pub fn resolve_names(&self) -> Result<Vec<&str>, String> {
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::with_capacity(self.columns.len());
        for c in &self.columns {
            if !seen.insert(c.name.as_str()) {
                return Err(format!("duplicate output column name: {}", c.name));
            }
            out.push(c.name.as_str());
        }
        Ok(out)
    }
}

/// Full signature of a function.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FunctionSignature {
    /// Identifier.
    pub id: FunctionId,
    /// Category.
    pub category: FunctionCategory,
    /// Inputs, in order.
    pub inputs: Vec<InputSpec>,
    /// Output.
    pub output: OutputSpec,
    /// Human-readable description.
    pub description: String,
}