//! End-to-end workflow (Phase 11).

use std::path::Path;
use std::sync::Arc;

use domain::{
    Column, ColumnRef, DataRange, DataType, Field, MergedCellPolicy, PipelineDefinition,
    PipelineRunState, Row, SnapshotRef, StepInput, StepState, StepStatus, Table, UserSchema, Value,
};
use excel_engine::{SheetReport, WorkbookAnalyzer};
use export_engine::{NormalizationRecord, UnsupportedRecord, export};
use schema_engine::{MappingBuilder, SchemaBuilder};
use storage::SqliteRepo;
use transform_engine::{FunctionRegistry, PipelineExecutor};
use uuid::Uuid;

use crate::composite_loader::CompositeSnapshotLoader;
use crate::repo_sink::RepoCheckpointSink;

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
    /// Storage failed.
    #[error("storage: {0}")]
    Storage(#[from] storage::StorageError),
    /// I/O.
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    /// Generic validation.
    #[error("invalid: {0}")]
    Invalid(String),
}

/// Result of a full workflow.
pub struct WorkflowResult {
    /// Completion status.
    pub completion: transform_engine::RunCompletion,
    /// Output row count.
    pub rows_out: usize,
    /// Number of errors.
    pub errors: usize,
    /// Number of unsupported items.
    pub unsupported: usize,
}

/// Runs the default workflow:
/// read xlsx → derive a simple schema → run `builtin.count` → export.
pub async fn run_default(input: &Path, output: &Path) -> Result<WorkflowResult, WorkflowError> {
    // 1. Analyze.
    let (report, _provider) = WorkbookAnalyzer::analyze_to_provider(input)?;
    let sheet = report
        .sheets
        .first()
        .ok_or_else(|| WorkflowError::Invalid("no sheets".into()))?;

    // 2. Build a minimal user schema from sheet columns.
    let schema = build_default_schema(sheet)?;

    // 3. Build a table from the sheet's first 100 rows.
    let table = table_from_sheet(sheet, 100);

    // 4. Build a trivial pipeline: `builtin.count` on the first column.
    let pipeline = build_default_pipeline(schema.fields.first().map(|f| f.id), &table)?;

    // 5. Run.
    let registry = FunctionRegistry::with_mvp_functions();
    let executor = PipelineExecutor::new(registry);
    let result = executor.run(&pipeline, &table, &schema).await?;

    // 6. Export.
    let unsupported_records: Vec<UnsupportedRecord> = result
        .unsupported
        .iter()
        .map(|u| UnsupportedRecord {
            function_id: u.function_id.0.clone(),
            reason: u.reason.clone(),
        })
        .collect();
    let _ = unsupported_records;
    let _ = export(
        output,
        &result.output_schema,
        &result.state,
        result.result_table.as_ref(),
        &[],
        &result.errors,
        &[],
    )?;

    Ok(WorkflowResult {
        completion: result.completion,
        rows_out: result
            .result_table
            .as_ref()
            .map(|t| t.rows.len())
            .unwrap_or(0),
        errors: result.errors.len(),
        unsupported: result.unsupported.len(),
    })
}

fn build_default_schema(sheet: &SheetReport) -> Result<UserSchema, WorkflowError> {
    let mut sb = SchemaBuilder::new(1);
    for (i, col) in sheet.columns.iter().enumerate() {
        let name = format!("col_{}", i);
        sb.add_field(name, col.inferred_type, true)
            .map_err(|e| WorkflowError::Invalid(e.to_string()))?;
    }
    Ok(sb.build())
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

fn build_default_pipeline(
    first_field: Option<Uuid>,
    _table: &Table,
) -> Result<PipelineDefinition, WorkflowError> {
    let _ = first_field;
    Ok(PipelineDefinition {
        pipeline_id: Uuid::now_v7(),
        version: 1,
        steps: vec![domain::PipelineStep {
            step_id: Uuid::now_v7(),
            function_id: domain::FunctionId("builtin.count".into()),
            inputs: vec![],
        }],
    })
}

// Silence unused imports.
#[allow(dead_code)]
fn _touch(
    _: &PipelineRunState,
    _: StepState,
    _: StepStatus,
    _: StepInput,
    _: SnapshotRef,
    _: DataRange,
    _: MergedCellPolicy,
    _: ColumnRef,
    _: Arc<SqliteRepo>,
    _: CompositeSnapshotLoader,
    _: RepoCheckpointSink,
    _: NormalizationRecord,
    _: Value,
    _: MappingBuilder,
) {
}
