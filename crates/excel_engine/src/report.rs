//! Workbook analysis output types.

use std::path::PathBuf;

use domain::{DataType, Value};

/// Full analysis of a workbook.
#[derive(Debug, Clone)]
pub struct WorkbookReport {
    /// Path to the analyzed file (absolute or as provided).
    pub path: PathBuf,
    /// One report per sheet, in workbook order.
    pub sheets: Vec<SheetReport>,
    /// Named tables discovered in the workbook.
    pub named_tables: Vec<NamedTable>,
    /// Named ranges discovered in the workbook.
    pub named_ranges: Vec<NamedRange>,
}

/// Analysis of a single sheet.
#[derive(Debug, Clone)]
pub struct SheetReport {
    /// Sheet name.
    pub name: String,
    /// `(rows, cols)` of the used range, or `None` if empty.
    pub dimensions: Option<(usize, usize)>,
    /// Candidate header rows, best first.
    pub header_candidates: Vec<HeaderCandidate>,
    /// Per-column analysis, in column order.
    pub columns: Vec<ColumnCandidate>,
    /// Sample rows (up to a fixed cap) for preview.
    pub sample_rows: Vec<Vec<Value>>,
    /// Cells that contain a formula.
    pub formula_cells: Vec<FormulaCell>,
}

/// A candidate header row.
#[derive(Debug, Clone)]
pub struct HeaderCandidate {
    /// 0-based row index.
    pub row_index: usize,
    /// Confidence in `[0.0, 1.0]`.
    pub confidence: f32,
    /// Human-readable reason.
    pub reason: String,
}

/// Per-column analysis.
#[derive(Debug, Clone)]
pub struct ColumnCandidate {
    /// 0-based column index.
    pub col_index: usize,
    /// Inferred type from non-null samples.
    pub inferred_type: DataType,
    /// Count of non-null values sampled.
    pub non_null_count: usize,
    /// Count of null values sampled.
    pub null_count: usize,
    /// Sample values (up to a fixed cap).
    pub samples: Vec<Value>,
}

/// A cell that holds a formula.
#[derive(Debug, Clone)]
pub struct FormulaCell {
    /// Sheet name.
    pub sheet: String,
    /// 0-based row.
    pub row: usize,
    /// 0-based col.
    pub col: usize,
    /// Formula text as stored.
    pub formula_text: String,
    /// Cached value, if any.
    pub cached: Option<Value>,
}

/// A named table defined in the workbook.
#[derive(Debug, Clone)]
pub struct NamedTable {
    /// Table name.
    pub name: String,
    /// Sheet name.
    pub sheet: String,
    /// Range occupied by the table.
    pub range: domain::DataRange,
}

/// A named range defined in the workbook.
#[derive(Debug, Clone)]
pub struct NamedRange {
    /// Range name.
    pub name: String,
    /// Sheet name.
    pub sheet: String,
    /// Range.
    pub range: domain::DataRange,
}
