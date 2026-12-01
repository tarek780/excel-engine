//! Integration tests for storage.

use std::sync::Arc;

use domain::{
    Blake3Hash, Column, DataType, Field, PipelineRunState, Repository, Row, SnapshotRef,
    SnapshotLoader, StepState, StepStatus, Table, TableSnapshot, UserSchema, Value,
};
use storage::{RepositorySnapshotLoader, SqliteRepo};

async fn fresh() -> SqliteRepo {
    let repo = SqliteRepo::connect("sqlite::memory:").await.unwrap();
    repo.migrate().await.unwrap();
    repo
}

fn table() -> Table {
    Table {
        columns: vec![Column {
            name: "x".into(),
            data_type: DataType::Integer,
        }],
        rows: vec![Row {
            values: vec![Value::Integer(1)],
        }],
    }
}

fn state_with(table: Table) -> PipelineRunState {
    PipelineRunState {
        run_id: uuid::Uuid::now_v7(),
        pipeline_id: uuid::Uuid::now_v7(),
        pipeline_version: 1,
        input_snapshot: TableSnapshot {
            data_ref: SnapshotRef::InMemory { data: table },
            row_count: 1,
            input_schema_hash: Blake3Hash([7; 32]),
        },
        step_states: vec![StepState {
            step_index: 0,
            step_id: uuid::Uuid::now_v7(),
            status: StepStatus::NotStarted,
            outputs: vec![],
            error: None,
        }],
        started_at: chrono::Utc::now(),
        last_updated: chrono::Utc::now(),
    }
}

#[tokio::test]
async fn save_load_roundtrip() {
    let repo = fresh().await;
    let s = state_with(table());
    let saved = repo.save_run_state(s.clone()).await.unwrap();
    // Saved state has Repository ref.
    assert!(matches!(
        saved.input_snapshot.data_ref,
        SnapshotRef::Repository { .. }
    ));
    // Load returns Repository ref.
    let loaded = repo.load_run_state(s.run_id).await.unwrap().unwrap();
    assert!(matches!(
        loaded.input_snapshot.data_ref,
        SnapshotRef::Repository { .. }
    ));
    assert_eq!(loaded.run_id, s.run_id);
}

#[tokio::test]
async fn loader_rejects_inmemory() {
    let repo = Arc::new(fresh().await);
    let loader = RepositorySnapshotLoader::new(repo);
    let r = SnapshotRef::InMemory { data: table() };
    let err = loader.load(&r).await.unwrap_err();
    assert!(matches!(err, domain::SnapshotError::SchemaMismatch));
}

#[tokio::test]
async fn loader_loads_repository_snapshot() {
    let repo = Arc::new(fresh().await);
    let s = state_with(table());
    let saved = repo.save_run_state(s).await.unwrap();
    let loader = RepositorySnapshotLoader::new(repo);
    let t = loader.load(&saved.input_snapshot.data_ref).await.unwrap();
    assert_eq!(t.rows.len(), 1);
}

#[tokio::test]
async fn fk_prevents_missing_snapshot() {
    let repo = fresh().await;
    let mut s = state_with(table());
    s.input_snapshot.data_ref = SnapshotRef::Repository {
        snapshot_id: uuid::Uuid::now_v7(), // not in snapshots
    };
    let err = repo.save_run_state(s).await.unwrap_err();
    assert!(matches!(err, domain::RepositoryError::SnapshotNotFound(_)));
}

// Silence unused.
#[allow(dead_code)]
fn _touch(_: UserSchema, _: Field) {}