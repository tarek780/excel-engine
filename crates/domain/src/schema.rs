//! Schema and source-mapping contracts.
//!
//! Three-way separation (ARCHITECTURE §2):
//! - [`UserSchema`] describes fields.
//! - [`SourceMapping`] binds fields to source columns.
//! - [`crate::pipeline::PipelineDefinition`] describes operations.
//!
//! The [`OutputSchema`] is derived from a pipeline and never merged
//! back into the user schema (D010, D011).

use serde::{Deserialize, Serialize};

use crate::function::OutputColumnSource;
use crate::value::DataType;

/// A single user-defined field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Field {
    /// Stable identifier.
    pub id: uuid::Uuid,
    /// User-facing name (free text, P1).
    pub user_name: String,
    /// Declared type.
    pub data_type: DataType,
    /// Whether `Null` is allowed.
    pub nullable: bool,
    /// Schema version this field belongs to.
    pub version: u32,
}

/// A user-defined schema (list of fields).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UserSchema {
    /// Fields.
    pub fields: Vec<Field>,
    /// Schema version.
    pub version: u32,
}

/// Reference to a column inside a source.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ColumnRef {
    /// By Excel letter (e.g. `"A"`).
    ByLetter(String),
    /// By 0-based index.
    ByIndex(usize),
    /// By header name (resolved against the header row).
    ByHeaderName(String),
}

/// Where a data range starts and ends.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DataRange {
    /// Explicit 0-based `(start_row, start_col, end_row, end_col)`.
    Explicit {
        /// 0-based start row.
        start_row: usize,
        /// 0-based start column.
        start_col: usize,
        /// 0-based end row (inclusive).
        end_row: usize,
        /// 0-based end column (inclusive).
        end_col: usize,
    },
    /// Start at a header row; extent inferred.
    FromHeader {
        /// 0-based header row.
        header_row: usize,
        /// Rows to skip after the header (0-based, D045).
        start_row_offset: usize,
    },
    /// The entire used range of the sheet.
    EntireSheet,
    /// A named range defined in the workbook.
    NamedRange(String),
}

/// Policy for merged cells.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MergedCellPolicy {
    /// Fail on any merged cell in the source.
    Reject,
    /// Only the top-left value is kept; others become `Null`.
    TopLeftOnly,
    /// Fill every merged cell with the top-left value.
    Fill,
}

/// A source specification (one workbook sheet).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SourceSpec {
    /// Stable identifier.
    pub source_id: uuid::Uuid,
    /// Alias used in the GUI.
    pub alias: String,
    /// Sheet name.
    pub sheet: String,
    /// 0-based header row, if any.
    pub header_row: Option<usize>,
    /// Data range.
    pub data_range: DataRange,
    /// Rows to skip before the header row.
    pub skip_rows: usize,
    /// Merged-cell handling.
    pub merged_cell_policy: MergedCellPolicy,
}

/// A binding between a field and a source column.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FieldBinding {
    /// `Field.id`.
    pub field_id: uuid::Uuid,
    /// `SourceSpec.source_id`.
    pub source_id: uuid::Uuid,
    /// Column reference inside the source.
    pub column: ColumnRef,
}

/// A mapping from user fields to source columns.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SourceMapping {
    /// Sources.
    pub sources: Vec<SourceSpec>,
    /// Bindings.
    pub field_bindings: Vec<FieldBinding>,
    /// Optional shared data range.
    pub data_range: Option<DataRange>,
    /// Merged-cell policy applied to sources by default.
    pub merged_cell_policy: MergedCellPolicy,
    /// Rows skipped before the header row.
    pub skip_rows: usize,
}

/// A single output-schema column.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OutputColumn {
    /// Output name.
    pub name: String,
    /// Output type.
    pub data_type: DataType,
    /// How the column is produced.
    pub source: OutputColumnSource,
}

/// The output schema of a pipeline (derived, never merged into `UserSchema`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OutputSchema {
    /// Columns.
    pub columns: Vec<OutputColumn>,
}
impl OutputSchema {
    /// Derives the expected output schema for `pipeline` from `schema`.
    ///
    /// Per ARCHITECTURE §2.4 and R-S4. Lives in `domain` so that
    /// `transform_engine` can compute the output schema without depending
    /// on `schema_engine` (DAG).
    pub fn derive(
        schema: &UserSchema,
        pipeline: &crate::pipeline::PipelineDefinition,
        signatures: &[crate::function::FunctionSignature],
    ) -> Result<OutputSchema, crate::error::DomainError> {
        use crate::function::FunctionCategory;
        use crate::function::OutputColumnSource;
        let mut cols: Vec<OutputColumn> = schema
            .fields
            .iter()
            .map(|f| OutputColumn {
                name: f.user_name.clone(),
                data_type: f.data_type,
                source: OutputColumnSource::Derived,
            })
            .collect();
        for (i, step) in pipeline.steps.iter().enumerate() {
            let sig = signatures
                .iter()
                .find(|s| s.id == step.function_id)
                .ok_or_else(|| {
                    crate::error::DomainError::InvalidPipeline(format!(
                        "unknown function: {}",
                        step.function_id
                    ))
                })?;
            match sig.category {
                FunctionCategory::TableOperation => {
                    let ts = sig.output.table_schema.as_ref().ok_or_else(|| {
                        crate::error::DomainError::InvalidPipeline(format!(
                            "missing table schema for {}",
                            step.function_id
                        ))
                    })?;
                    for oc in &ts.columns {
                        cols.push(OutputColumn {
                            name: oc.name.clone(),
                            data_type: oc.data_type,
                            source: oc.source.clone(),
                        });
                    }
                }
                _ => {
                    let name = format!("{}_{}", step.function_id.0, i);
                    let data_type =
                        sig.output.data_type.unwrap_or(crate::value::DataType::Text);
                    cols.push(OutputColumn {
                        name,
                        data_type,
                        source: OutputColumnSource::Derived,
                    });
                }
            }
        }
        Ok(OutputSchema { columns: cols })
    }
}