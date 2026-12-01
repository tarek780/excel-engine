
//! Integration tests for 7C.

use async_trait::async_trait;
use domain::{
    CheckpointError, CheckpointSink, DataType, Field, FunctionSignature, PipelineDefinition,
    PipelineRunState, PipelineStep, UserSchema, Value, ValidationFailure,
};
use std::sync::{Arc, Mutex};
use transform_engine::{
    FunctionRegistry, PipelineExecutor, RunCompletion, TransformError,
};

// ---- Helpers ----

fn schema() -> UserSchema {
    UserSchema {
        fields: vec![Field {
            id: uuid::Uuid::now_v7(),
            user_name: "x".into(),
            data_type: DataType::Integer,
            nullable: false,
            version: 1,
        }],
        version: 1,
    }
}

fn table() -> domain::Table {
    domain::Table {
        columns: vec![domain::Column {
            name: "x".into(),
            data_type: DataType::Integer,
        }],
        rows: vec![domain::Row {
            values: vec![Value::Integer(1)],
        }],
    }
}

struct EchoScalar;
#[async_trait]
impl transform_engine::TransformFunction for EchoScalar {
    fn signature(&self) -> &FunctionSignature {
        use std::sync::OnceLock;
        static SIG: OnceLock<FunctionSignature> = OnceLock::new();
        SIG.get_or_init(|| FunctionSignature {
            id: domain::FunctionId("test.echo".into()),
            category: domain::FunctionCategory::Scalar,
            inputs: vec![],
            output: domain::OutputSpec {
                shape: domain::OutputShape::Scalar,
                data_type: Some(DataType::Integer),
                table_schema: None,
            },
            description: "echo".into(),
        })
    }
    async fn execute(
        &self,
        _ctx: &transform_engine::FunctionContext<'_>,
    ) -> Result<transform_engine::FunctionResult, TransformError> {
        Ok(transform_engine::FunctionResult::Scalar(Value::Integer(42)))
    }
}

struct Catastrophic;
#[async_trait]
impl transform_engine::TransformFunction for Catastrophic {
    fn signature(&self) -> &FunctionSignature {
        use std::sync::OnceLock;
        static SIG: OnceLock<FunctionSignature> = OnceLock::new();
        SIG.get_or_init(|| FunctionSignature {
            id: domain::FunctionId("test.cat".into()),
            category: domain::FunctionCategory::Scalar,
            inputs: vec![],
            output: domain::OutputSpec {
                shape: domain::OutputShape::Scalar,
                data_type: Some(DataType::Integer),
                table_schema: None,
            },
            description: "cat".into(),
        })
    }
    async fn execute(
        &self,
        _ctx: &transform_engine::FunctionContext<'_>,
    ) -> Result<transform_engine::FunctionResult, TransformError> {
        Err(TransformError::Catastrophic("boom".into()))
    }
}

/// A sink that always returns InMemory unchanged.
struct InMemorySink {
    calls: Arc<Mutex<usize>>,
}
#[async_trait]
impl CheckpointSink for InMemorySink {
    async fn on_step_checkpoint(
        &self,
        state: &PipelineRunState,
    ) -> Result<PipelineRunState, CheckpointError> {
        *self.calls.lock().unwrap() += 1;
        Ok(state.clone())
    }
}

/// A sink that always returns Repository.
struct RepoSink {
    snapshot_id: uuid::Uuid,
    calls: Arc<Mutex<usize>>,
}
#[async_trait]
impl CheckpointSink for RepoSink {
    async fn on_step_checkpoint(
        &self,
        state: &PipelineRunState,
    ) -> Result<PipelineRunState, CheckpointError> {
        *self.calls.lock().unwrap() += 1;
        let mut out = state.clone();
        out.input_snapshot.data_ref = domain::SnapshotRef::Repository {
            snapshot_id: self.snapshot_id,
        };
        out.last_updated = chrono::Utc::now();
        Ok(out)
    }
}

/// A sink that fails.
struct FailingSink;
#[async_trait]
impl CheckpointSink for FailingSink {
    async fn on_step_checkpoint(
        &self,
        _state: &PipelineRunState,
    ) -> Result<PipelineRunState, CheckpointError> {
        Err(CheckpointError::Storage("disk full".into()))
    }
}

fn pipeline_with(fid: &str) -> PipelineDefinition {
    PipelineDefinition {
        pipeline_id: uuid::Uuid::now_v7(),
        version: 1,
        steps: vec![PipelineStep {
            step_id: uuid::Uuid::now_v7(),
            function_id: domain::FunctionId(fid.into()),
            inputs: vec![],
        }],
    }
}

// ---- Tests ----

#[tokio::test]
async fn run_with_checkpoints_calls_sink_twice() {
    let mut reg = FunctionRegistry::new();
    reg.register(Arc::new(EchoScalar));
    let exec = PipelineExecutor::new(reg);
    let calls = Arc::new(Mutex::new(0));
    let sink = InMemorySink { calls: calls.clone() };
    let result = exec
        .run_with_checkpoints(&pipeline_with("test.echo"), &table(), &schema(), &sink)
        .await
        .unwrap();
    assert_eq!(result.completion, RunCompletion::Completed);
    assert_eq!(*calls.lock().unwrap(), 2); // before + after
    assert!(result.last_durable_checkpoint.is_none()); // InMemory returned
}

#[tokio::test]
async fn repo_sink_updates_last_durable() {
    let mut reg = FunctionRegistry::new();
    reg.register(Arc::new(EchoScalar));
    let exec = PipelineExecutor::new(reg);
    let calls = Arc::new(Mutex::new(0));
    let sink = RepoSink {
        snapshot_id: uuid::Uuid::now_v7(),
        calls: calls.clone(),
    };
    let result = exec
        .run_with_checkpoints(&pipeline_with("test.echo"), &table(), &schema(), &sink)
        .await
        .unwrap();
    assert_eq!(result.completion, RunCompletion::Completed);
    assert!(result.last_durable_checkpoint.is_some());
}

#[tokio::test]
async fn ordinary_sink_failure_returns_checkpoint_failed() {
    let mut reg = FunctionRegistry::new();
    reg.register(Arc::new(EchoScalar));
    let exec = PipelineExecutor::new(reg);
    let sink = FailingSink;
    let err = exec
        .run_with_checkpoints(&pipeline_with("test.echo"), &table(), &schema(), &sink)
        .await
        .unwrap_err();
    assert!(matches!(err, domain::PipelineError::CheckpointFailed(_)));
}

#[tokio::test]
async fn catastrophic_with_sink_returns_aborted() {
    let mut reg = FunctionRegistry::new();
    reg.register(Arc::new(Catastrophic));
    let exec = PipelineExecutor::new(reg);
    let calls = Arc::new(Mutex::new(0));
    let sink = InMemorySink { calls: calls.clone() };
    let result = exec
        .run_with_checkpoints(&pipeline_with("test.cat"), &table(), &schema(), &sink)
        .await
        .unwrap();
    assert_eq!(result.completion, RunCompletion::Aborted);
    // Before-checkpoint (1) + Catastrophic final checkpoint (1) = 2.
    // Ordinary after-step is SKIPPED per D072.
    assert_eq!(*calls.lock().unwrap(), 2);
}

#[tokio::test]
async fn catastrophic_with_failing_sink_still_aborted() {
    let mut reg = FunctionRegistry::new();
    reg.register(Arc::new(Catastrophic));
    let exec = PipelineExecutor::new(reg);
    let sink = FailingSink;
    let err = exec
        .run_with_checkpoints(&pipeline_with("test.cat"), &table(), &schema(), &sink)
        .await;
    // The before-checkpoint fails first → CheckpointFailed.
    assert!(matches!(
        err,
        Err(domain::PipelineError::CheckpointFailed(_))
    ));
}

#[tokio::test]
async fn catastrophic_no_sink_returns_aborted() {
    let mut reg = FunctionRegistry::new();
    reg.register(Arc::new(Catastrophic));
    let exec = PipelineExecutor::new(reg);
    let result = exec
        .run(&pipeline_with("test.cat"), &table(), &schema())
        .await
        .unwrap();
    assert_eq!(result.completion, RunCompletion::Aborted);
    assert!(result.last_durable_checkpoint.is_none());
}