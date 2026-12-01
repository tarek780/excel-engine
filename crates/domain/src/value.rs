//! Cell-level value model and access contract.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::error::DomainError;

/// A single data value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Value {
    /// "No value".
    Null,
    /// 64-bit signed integer.
    Integer(i64),
    /// Arbitrary-precision decimal (money-safe, D004).
    Decimal(rust_decimal::Decimal),
    /// UTF-8 text.
    Text(String),
    /// Calendar date (no time component).
    Date(chrono::NaiveDate),
    /// Boolean.
    Boolean(bool),
    /// Categorized text (D035).
    Category(String),
}

/// Declared data type of a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DataType {
    /// Null type.
    Null,
    /// Integer.
    Integer,
    /// Decimal.
    Decimal,
    /// Text.
    Text,
    /// Date.
    Date,
    /// Boolean.
    Boolean,
    /// Category.
    Category,
}

impl Value {
    /// Returns the corresponding `DataType`.
    pub fn data_type(&self) -> DataType {
        match self {
            Value::Null => DataType::Null,
            Value::Integer(_) => DataType::Integer,
            Value::Decimal(_) => DataType::Decimal,
            Value::Text(_) => DataType::Text,
            Value::Date(_) => DataType::Date,
            Value::Boolean(_) => DataType::Boolean,
            Value::Category(_) => DataType::Category,
        }
    }
}

/// How a cell's value was obtained.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ValueResolution {
    /// Read directly from a non-formula cell.
    Direct,
    /// Read from Excel's cached value.
    Cached,
    /// Evaluated by `formula_engine`.
    Evaluated,
    /// Formula unsupported and no cached value available.
    Unsupported,
    /// Normalized from another value by the user-approved adapter.
    Normalized,
}

/// A single cell as seen by the domain.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CellData {
    /// Non-formula cell value. `Value::Null` if the cell holds a formula.
    pub raw: Value,
    /// Formula text as stored, if any.
    pub formula_text: Option<String>,
    /// Excel-cached value, if any.
    pub cached: Option<Value>,
    /// How this cell's effective value was obtained.
    pub resolution: ValueResolution,
}

/// Access contract for cells, consumed by `formula_engine`.
///
/// 0-based coordinates internally (D039).
#[async_trait]
pub trait CellReferenceProvider: Send + Sync {
    /// Returns the cell at `(sheet, row, col)`, or `None` if empty.
    async fn get_cell(
        &self,
        sheet: &str,
        row: usize,
        col: usize,
    ) -> Result<Option<CellData>, DomainError>;

    /// Returns sheet names in workbook order.
    fn sheet_names(&self) -> Vec<String>;

    /// Returns `(rows, cols)` of the used range, or `None` if empty.
    fn dimensions(&self, sheet: &str) -> Option<(usize, usize)>;
}