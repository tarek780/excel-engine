//! Integration tests for export_engine.

use domain::{
    Blake3Hash, DataType, OutputColumn, OutputColumnSource, OutputSchema, PipelineRunState,
    SnapshotRef, StepError, TableSnapshot, Value,
};
use export_engine::{export, NormalizationRecord, UnsupportedRecord};

fn state() -> PipelineRunState {
    PipelineRunState {
        run_id: uuid::Uuid::now_v7(),
        pipeline_id: uuid::Uuid::now_v7(),
        pipeline_version: 1,
        input_snapshot: TableSnapshot {
            data_ref: SnapshotRef::InMemory {
                data: domain::Table {
                    columns: vec![],
                    rows: vec![],
                },
            },
            row_count: 0,
            input_schema_hash: Blake3Hash([0; 32]),
        },
        step_states: vec![],
        started_at: chrono::Utc::now(),
        last_updated: chrono::Utc::now(),
    }
}

#[test]
fn export_writes_file() {
    let f = tempfile::NamedTempFile::new().unwrap();
    let schema = OutputSchema {
        columns: vec![OutputColumn {
            name: "x".into(),
            data_type: DataType::Integer,
            source: OutputColumnSource::Derived,
        }],
    };
    let table = domain::Table {
        columns: vec![domain::Column {
            name: "x".into(),
            data_type: DataType::Integer,
        }],
        rows: vec![domain::Row {
            values: vec![Value::Integer(42)],
        }],
    };
    let unsupported = vec![UnsupportedRecord {
        function_id: "builtin.foo".into(),
        reason: "unknown".into(),
    }];
    let errors = vec![StepError {
        function_id: domain::FunctionId("builtin.bar".into()),
        message: "err".into(),
        inputs: vec![],
    }];
    let norms = vec![NormalizationRecord {
        sheet: "Data".into(),
        row: 0,
        col: 0,
        original: "  x  ".into(),
        applied: "x".into(),
        kind: "TrimWhitespace".into(),
    }];
    export(
        f.path(),
        &schema,
        &state(),
        Some(&table),
        &unsupported,
        &errors,
        &norms,
    )
    .unwrap();
    let md = std::fs::metadata(f.path()).unwrap();
    assert!(md.len() > 0);
}