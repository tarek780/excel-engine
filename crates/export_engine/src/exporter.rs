//! Xlsx exporter.

use std::path::Path;

use domain::{OutputSchema, PipelineRunState, StepError, Table, Value};
use rust_xlsxwriter::Workbook;

use crate::error::ExportError;
use crate::sheet::{write_table, write_value};

/// A record of an unsupported function.
#[derive(Debug, Clone)]
pub struct UnsupportedRecord {
    /// Function id.
    pub function_id: String,
    /// Why it was rejected.
    pub reason: String,
}

/// A record of an applied normalization.
#[derive(Debug, Clone)]
pub struct NormalizationRecord {
    /// Source sheet.
    pub sheet: String,
    /// 0-based row.
    pub row: usize,
    /// 0-based col.
    pub col: usize,
    /// Original value (text form).
    pub original: String,
    /// Applied value (text form).
    pub applied: String,
    /// Kind (e.g. `TrimWhitespace`).
    pub kind: String,
}

/// Exports a full report to `path`.
#[allow(clippy::too_many_arguments)]
pub fn export(
    path: impl AsRef<Path>,
    output_schema: &OutputSchema,
    state: &PipelineRunState,
    result_table: Option<&Table>,
    unsupported: &[UnsupportedRecord],
    errors: &[StepError],
    normalizations: &[NormalizationRecord],
) -> Result<(), ExportError> {
    let mut wb = Workbook::new();

    // 1. OutputSchema sheet.
    {
        let ws = wb.add_worksheet();
        ws.set_name("OutputSchema")?;
        ws.write_string(0, 0, "name")?;
        ws.write_string(0, 1, "data_type")?;
        ws.write_string(0, 2, "source")?;
        for (i, col) in output_schema.columns.iter().enumerate() {
            let r = (i + 1) as u32;
            ws.write_string(r, 0, &col.name)?;
            ws.write_string(r, 1, &format!("{:?}", col.data_type))?;
            ws.write_string(r, 2, &format!("{:?}", col.source))?;
        }
    }

    // 2. ResultTable sheet.
    if let Some(t) = result_table {
        write_table(&mut wb, "ResultTable", t)?;
    } else {
        let ws = wb.add_worksheet();
        ws.set_name("ResultTable")?;
        ws.write_string(0, 0, "(no result table)")?;
    }

    // 3. Unsupported sheet.
    {
        let ws = wb.add_worksheet();
        ws.set_name("Unsupported")?;
        ws.write_string(0, 0, "function_id")?;
        ws.write_string(0, 1, "reason")?;
        for (i, u) in unsupported.iter().enumerate() {
            let r = (i + 1) as u32;
            ws.write_string(r, 0, &u.function_id)?;
            ws.write_string(r, 1, &u.reason)?;
        }
    }

    // 4. Errors sheet.
    {
        let ws = wb.add_worksheet();
        ws.set_name("Errors")?;
        ws.write_string(0, 0, "function_id")?;
        ws.write_string(0, 1, "message")?;
        for (i, e) in errors.iter().enumerate() {
            let r = (i + 1) as u32;
            ws.write_string(r, 0, &e.function_id.0)?;
            ws.write_string(r, 1, &e.message)?;
        }
    }

    // 5. Normalization sheet.
    {
        let ws = wb.add_worksheet();
        ws.set_name("Normalization")?;
        ws.write_string(0, 0, "sheet")?;
        ws.write_string(0, 1, "row")?;
        ws.write_string(0, 2, "col")?;
        ws.write_string(0, 3, "original")?;
        ws.write_string(0, 4, "applied")?;
        ws.write_string(0, 5, "kind")?;
        for (i, n) in normalizations.iter().enumerate() {
            let r = (i + 1) as u32;
            ws.write_string(r, 0, &n.sheet)?;
            ws.write_number(r, 1, n.row as f64)?;
            ws.write_number(r, 2, n.col as f64)?;
            ws.write_string(r, 3, &n.original)?;
            ws.write_string(r, 4, &n.applied)?;
            ws.write_string(r, 5, &n.kind)?;
        }
    }

    // 6. Run summary sheet (bonus).
    {
        let ws = wb.add_worksheet();
        ws.set_name("RunSummary")?;
        ws.write_string(0, 0, "run_id")?;
        ws.write_string(0, 1, &state.run_id.to_string())?;
        ws.write_string(1, 0, "pipeline_id")?;
        ws.write_string(1, 1, &state.pipeline_id.to_string())?;
        ws.write_string(2, 0, "pipeline_version")?;
        ws.write_number(2, 1, state.pipeline_version as f64)?;
        ws.write_string(3, 0, "started_at")?;
        ws.write_string(3, 1, &state.started_at.to_rfc3339())?;
        ws.write_string(4, 0, "last_updated")?;
        ws.write_string(4, 1, &state.last_updated.to_rfc3339())?;
    }

    wb.save(path)?;
    Ok(())
}

// Silence unused import warning.
#[allow(dead_code)]
fn _touch(_: Value) {}