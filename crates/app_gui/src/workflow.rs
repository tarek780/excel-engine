//! Workflow execution from the GUI.

use std::path::{Path, PathBuf};

use super::state::ColumnInfo;
use domain::{
    Column, ColumnRef, DataType, PipelineDefinition, PipelineStep, Row, StepInput, Table,
    UserSchema, Value,
};
use excel_engine::{SheetReport, WorkbookAnalyzer};
use export_engine::{UnsupportedRecord, export};
use schema_engine::SchemaBuilder;
use transform_engine::{FunctionRegistry, PipelineExecutor};

use crate::state::{OperationSpec, WorkflowSummary};

/// Errors from the workflow.
#[derive(Debug, thiserror::Error)]
pub enum WorkflowError {
    /// Excel engine failed.
    #[error("excel: {0}")]
    Excel(#[from] excel_engine::ExcelError),
    /// Pipeline failed.
    #[error("pipeline: {0}")]
    Pipeline(#[from] domain::PipelineError),
    /// Export failed.
    #[error("export: {0}")]
    Export(#[from] export_engine::ExportError),
    /// I/O.
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    /// Generic.
    #[error("invalid: {0}")]
    Invalid(String),
}

pub fn analyze(
    input: &Path,
) -> Result<(UserSchema, Table, Vec<crate::state::ColumnInfo>), WorkflowError> {
    let (report, _provider) = WorkbookAnalyzer::analyze_to_provider(input)?;
    let sheet = report
        .sheets
        .first()
        .ok_or_else(|| WorkflowError::Invalid("no sheets".into()))?;
    analyze_sheet(sheet)
}

/// Analyzes a specific sheet (by name) or the first one if `sheet_name` is None.
pub fn analyze_sheet_by_name(
    input: &Path,
    sheet_name: Option<&str>,
) -> Result<
    (
        UserSchema,
        Table,
        Vec<crate::state::ColumnInfo>,
        Vec<String>,
    ),
    WorkflowError,
> {
    let (report, _provider) = WorkbookAnalyzer::analyze_to_provider(input)?;
    let sheet = match sheet_name {
        Some(name) => report
            .sheets
            .iter()
            .find(|s| s.name == name)
            .ok_or_else(|| WorkflowError::Invalid(format!("sheet not found: {}", name)))?,
        None => report
            .sheets
            .first()
            .ok_or_else(|| WorkflowError::Invalid("no sheets".into()))?,
    };
    let (schema, table, infos) = analyze_sheet(sheet)?;
    let names: Vec<String> = report.sheets.iter().map(|s| s.name.clone()).collect();
    Ok((schema, table, infos, names))
}

fn analyze_sheet(
    sheet: &excel_engine::SheetReport,
) -> Result<(UserSchema, Table, Vec<crate::state::ColumnInfo>), WorkflowError> {
    // Try to read real headers from the best header candidate.
    let header_row = sheet.header_candidates.first().map(|h| h.row_index);

    // If header exists and sample_rows contains it, use its text as names.
    let header_names: Option<Vec<String>> = header_row.and_then(|h| {
        sheet.sample_rows.get(h).map(|row| {
            row.iter()
                .enumerate()
                .map(|(i, v)| match v {
                    domain::Value::Text(s) | domain::Value::Category(s) if !s.is_empty() => {
                        s.clone()
                    }
                    _ => format!("col_{}", i),
                })
                .collect()
        })
    });

    let mut sb = SchemaBuilder::new(1);
    let mut infos = Vec::new();
    for (i, col) in sheet.columns.iter().enumerate() {
        let name = header_names
            .as_ref()
            .and_then(|v| v.get(i))
            .cloned()
            .unwrap_or_else(|| format!("col_{}", i));
        sb.add_field(name.clone(), col.inferred_type, true)
            .map_err(|e| WorkflowError::Invalid(e.to_string()))?;
        infos.push(crate::state::ColumnInfo {
            index: i,
            name,
            data_type: format!("{:?}", col.inferred_type),
        });
    }
    let schema = sb.build();

    // Table starts after the header.
    let data_start = header_row.map(|h| h + 1).unwrap_or(0);
    let rows: Vec<domain::Row> = sheet
        .sample_rows
        .iter()
        .skip(data_start)
        .take(500)
        .map(|r| domain::Row { values: r.clone() })
        .collect();
    let cols: Vec<domain::Column> = infos
        .iter()
        .map(|c| domain::Column {
            name: c.name.clone(),
            data_type: domain::DataType::Text,
        })
        .collect();
    let table = domain::Table {
        columns: cols,
        rows,
    };
    Ok((schema, table, infos))
}

/// Analyzes only metadata (headers + column types + sheet names).
pub fn analyze_metadata(input: &Path) -> Result<(Vec<ColumnInfo>, Vec<String>), WorkflowError> {
    let (report, _provider) = WorkbookAnalyzer::analyze_to_provider(input)?;
    let sheet = report
        .sheets
        .first()
        .ok_or_else(|| WorkflowError::Invalid("no sheets".into()))?;
    let (_, _, infos) = analyze_sheet(sheet)?;
    let names: Vec<String> = report.sheets.iter().map(|s| s.name.clone()).collect();
    Ok((infos, names))
}

/// Runs a list of operations end-to-end.
pub async fn run_ops(
    input_path: &Path,
    output_path: &Path,
    ops: &[OperationSpec],
    sheet_name: Option<&str>,
) -> Result<WorkflowSummary, WorkflowError> {
    let (schema, table, _infos, _sheets) = analyze_sheet_by_name(input_path, sheet_name)?;
    if ops.is_empty() {
        return Err(WorkflowError::Invalid("no operations".into()));
    }
    let pipeline = build_pipeline(ops)?;

    let registry = FunctionRegistry::with_mvp_functions();
    let executor = PipelineExecutor::new(registry);
    let result = executor.run(&pipeline, &table, &schema).await?;

    let unsupported_records: Vec<UnsupportedRecord> = result
        .unsupported
        .iter()
        .map(|u| UnsupportedRecord {
            function_id: u.function_id.0.clone(),
            reason: u.reason.clone(),
        })
        .collect();
    export(
        output_path,
        &result.output_schema,
        &result.state,
        result.result_table.as_ref(),
        &unsupported_records,
        &result.errors,
        &[],
    )?;

    let step_outputs: Vec<String> = result
        .state
        .step_states
        .iter()
        .map(|s| format!("{:?} -> {:?}", s.status, s.outputs))
        .collect();

    Ok(WorkflowSummary {
        rows_out: result
            .result_table
            .as_ref()
            .map(|t| t.rows.len())
            .unwrap_or(0),
        errors: result.errors.len(),
        unsupported: result.unsupported.len(),
        completion: format!("{:?}", result.completion),
        step_outputs,
        output_path: PathBuf::from(output_path),
    })
}

fn build_pipeline(ops: &[OperationSpec]) -> Result<PipelineDefinition, WorkflowError> {
    let mut steps = Vec::with_capacity(ops.len());
    for (i, op) in ops.iter().enumerate() {
        if op.columns.is_empty() {
            return Err(WorkflowError::Invalid(format!(
                "operation {} has no columns",
                i
            )));
        }
        let inputs: Vec<StepInput> = op
            .columns
            .iter()
            .map(|&idx| StepInput::ColumnRef(ColumnRef::ByIndex(idx)))
            .collect();
        steps.push(PipelineStep {
            step_id: uuid::Uuid::now_v7(),
            function_id: domain::FunctionId(op.kind.function_id().into()),
            inputs,
        });
    }
    Ok(PipelineDefinition {
        pipeline_id: uuid::Uuid::now_v7(),
        version: 1,
        steps,
    })
}

fn table_from_sheet(sheet: &SheetReport, max_rows: usize) -> Table {
    let cols: Vec<Column> = (0..sheet.columns.len())
        .map(|i| Column {
            name: format!("col_{}", i),
            data_type: DataType::Text,
        })
        .collect();
    let rows: Vec<Row> = sheet
        .sample_rows
        .iter()
        .take(max_rows)
        .map(|r| Row { values: r.clone() })
        .collect();
    Table {
        columns: cols,
        rows,
    }
}

// Silence unused.
#[allow(dead_code)]
fn _touch(_: Value) {}
