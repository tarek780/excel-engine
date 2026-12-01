//! Workbook analyzer.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use calamine::{Data, Reader, Sheets, open_workbook_auto};
use domain::{CellData, DataRange, Value, ValueResolution};

use crate::error::ExcelError;
use crate::provider::{CalamineProvider, SheetData, convert_cell, f64_to_value, infer_type};
use crate::report::{
    ColumnCandidate, FormulaCell, HeaderCandidate, NamedRange, NamedTable, SheetReport,
    WorkbookReport,
};

/// Maximum sample rows per sheet.
const MAX_SAMPLE_ROWS: usize = 20;
/// Maximum sample values per column.
const MAX_COL_SAMPLES: usize = 10;
/// Maximum header candidates per sheet.
const MAX_HEADER_CANDIDATES: usize = 5;

/// Analyzes `.xlsx` files into a [`WorkbookReport`].
pub struct WorkbookAnalyzer;

impl WorkbookAnalyzer {
    /// Analyzes the workbook at `path`.
    pub fn analyze(path: impl AsRef<Path>) -> Result<WorkbookReport, ExcelError> {
        let path = path.as_ref();
        let mut sheets = open_workbook_auto(path)?;
        let sheet_names = sheets.sheet_names().to_vec();
        let mut reports = Vec::with_capacity(sheet_names.len());
        for name in &sheet_names {
            reports.push(analyze_sheet(&mut sheets, name)?);
        }
        Ok(WorkbookReport {
            path: PathBuf::from(path),
            sheets: reports,
            // NOTE (Phase 3): named tables/ranges are not exposed by
            // calamine's stable API yet; populated in a later phase.
            named_tables: Vec::new(),
            named_ranges: Vec::new(),
        })
    }

    /// Analyzes the workbook and returns a ready-to-use
    /// [`CalamineProvider`] alongside the report.
    pub fn analyze_to_provider(
        path: impl AsRef<Path>,
    ) -> Result<(WorkbookReport, CalamineProvider), ExcelError> {
        let path = path.as_ref();
        let mut sheets = open_workbook_auto(path)?;
        let sheet_names = sheets.sheet_names().to_vec();
        let mut reports = Vec::with_capacity(sheet_names.len());
        let mut provider_sheets = HashMap::with_capacity(sheet_names.len());
        for name in &sheet_names {
            let (report, sheet_data) = analyze_sheet_with_data(&mut sheets, name)?;
            reports.push(report);
            provider_sheets.insert(name.clone(), sheet_data);
        }
        Ok((
            WorkbookReport {
                path: PathBuf::from(path),
                sheets: reports,
                named_tables: Vec::new(),
                named_ranges: Vec::new(),
            },
            CalamineProvider::new(provider_sheets, sheet_names),
        ))
    }
}

fn analyze_sheet(
    sheets: &mut Sheets<std::io::BufReader<std::fs::File>>,
    name: &str,
) -> Result<SheetReport, ExcelError> {
    let (report, _data) = analyze_sheet_with_data(sheets, name)?;
    Ok(report)
}

fn analyze_sheet_with_data(
    sheets: &mut Sheets<std::io::BufReader<std::fs::File>>,
    name: &str,
) -> Result<(SheetReport, SheetData), ExcelError> {
    let range = sheets
        .worksheet_range(name)
        .map_err(|e| ExcelError::Calamine(e))?;

    let dims = if range.is_empty() {
        None
    } else {
        let (rows, cols) = range.get_size();
        Some((rows, cols))
    };

    let mut cells: HashMap<(usize, usize), CellData> = HashMap::new();
    let mut formula_cells: Vec<FormulaCell> = Vec::new();
    let mut sample_rows: Vec<Vec<Value>> = Vec::new();

    if let Some((rows, cols)) = dims {
        for r in 0..rows {
            let mut row_vals: Vec<Value> = Vec::with_capacity(cols);
            for c in 0..cols {
                let raw = range.get_value((r as u32, c as u32)).cloned();
                match raw {
                    Some(data) => {
                        let cd = convert_cell(data.clone());
                        if let Data::String(s) = &data {
                            // Calamine exposes formulas as strings prefixed by '='
                            // in some configurations; detect and record.
                            if s.starts_with('=') {
                                formula_cells.push(FormulaCell {
                                    sheet: name.to_string(),
                                    row: r,
                                    col: c,
                                    formula_text: s.clone(),
                                    cached: None,
                                });
                            }
                        }
                        row_vals.push(cd.raw.clone());
                        cells.insert((r, c), cd);
                    }
                    None => row_vals.push(Value::Null),
                }
            }
            if sample_rows.len() < MAX_SAMPLE_ROWS {
                sample_rows.push(row_vals);
            }
        }
    }

    // Per-column candidates.
    let mut columns: Vec<ColumnCandidate> = Vec::new();
    if let Some((rows, cols)) = dims {
        for c in 0..cols {
            let mut samples: Vec<Value> = Vec::new();
            let mut non_null = 0usize;
            let mut nulls = 0usize;
            let mut type_samples: Vec<Value> = Vec::new();
            for r in 0..rows {
                if let Some(cd) = cells.get(&(r, c)) {
                    if matches!(cd.raw, Value::Null) {
                        nulls += 1;
                    } else {
                        non_null += 1;
                        type_samples.push(cd.raw.clone());
                        if samples.len() < MAX_COL_SAMPLES {
                            samples.push(cd.raw.clone());
                        }
                    }
                }
            }
            columns.push(ColumnCandidate {
                col_index: c,
                inferred_type: infer_type(&type_samples),
                non_null_count: non_null,
                null_count: nulls,
                samples,
            });
        }
    }

    // Header candidates: score rows by "non-empty + mostly text" heuristic.
    let mut header_candidates: Vec<HeaderCandidate> = Vec::new();
    if let Some((rows, cols)) = dims {
        for r in 0..rows.min(10) {
            let mut non_empty = 0usize;
            let mut text_like = 0usize;
            for c in 0..cols {
                if let Some(cd) = cells.get(&(r, c)) {
                    if !matches!(cd.raw, Value::Null) {
                        non_empty += 1;
                        if matches!(cd.raw, Value::Text(_)) {
                            text_like += 1;
                        }
                    }
                }
            }
            if non_empty == 0 {
                continue;
            }
            let text_ratio = text_like as f32 / non_empty as f32;
            if text_ratio >= 0.6 {
                header_candidates.push(HeaderCandidate {
                    row_index: r,
                    confidence: text_ratio,
                    reason: format!("{} of {} non-empty cells are text", text_like, non_empty),
                });
            }
        }
        header_candidates.sort_by(|a, b| {
            b.confidence
                .partial_cmp(&a.confidence)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        header_candidates.truncate(MAX_HEADER_CANDIDATES);
    }

    let report = SheetReport {
        name: name.to_string(),
        dimensions: dims,
        header_candidates,
        columns,
        sample_rows,
        formula_cells,
    };
    let sheet_data = SheetData {
        dimensions: dims,
        cells,
    };
    Ok((report, sheet_data))
}

// Suppress unused warnings for helper functions referenced only from
// provider::tests or future phases.
#[allow(dead_code)]
fn _touch_helpers() {
    let _ = f64_to_value(0.0);
    let _ = ValueResolution::Direct;
    let _ = DataRange::EntireSheet;
}
