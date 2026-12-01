//! In-memory tabular data.

use serde::{Deserialize, Serialize};

use crate::value::{DataType, Value};

/// A single column definition (name + type).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Column {
    /// Column name.
    pub name: String,
    /// Column data type.
    pub data_type: DataType,
}

/// A single row (values aligned with the table's columns).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Row {
    /// Values, one per column.
    pub values: Vec<Value>,
}

/// An in-memory table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Table {
    /// Column definitions.
    pub columns: Vec<Column>,
    /// Rows.
    pub rows: Vec<Row>,
}

impl Table {
    /// Structural equality of table *data* (columns + rows).
    ///
    /// Used by D069 for the `InMemory → InMemory` transition check.
    /// This is equivalent to `PartialEq` for `Table`, exposed as a
    /// named method for clarity at call sites.
    pub fn structural_eq(&self, other: &Table) -> bool {
        self == other
    }
}