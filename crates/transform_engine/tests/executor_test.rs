//! Integration tests for 7B.

use domain::FunctionSignature;
use domain::{DataType, Field, PipelineDefinition, PipelineStep, StepInput, UserSchema, Value};
use std::sync::Arc;
use transform_engine::{
    FunctionRegistry, FunctionResult, PipelineExecutor, RunCompletion, TransformFunction,
};

fn single_field_schema() -> UserSchema {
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

fn trivial_table() -> domain::Table {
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

/// A dummy function that returns a fixed scalar.
struct EchoScalar;
#[async_trait::async_trait]
impl TransformFunction for EchoScalar {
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
    ) -> Result<FunctionResult, transform_engine::TransformError> {
        Ok(FunctionResult::Scalar(Value::Integer(42)))
    }
}

#[tokio::test]
async fn run_completes_on_success() {
    let mut reg = FunctionRegistry::new();
    reg.register(Arc::new(EchoScalar));
    let exec = PipelineExecutor::new(reg);

    let pipeline = PipelineDefinition {
        pipeline_id: uuid::Uuid::now_v7(),
        version: 1,
        steps: vec![PipelineStep {
            step_id: uuid::Uuid::now_v7(),
            function_id: domain::FunctionId("test.echo".into()),
            inputs: vec![],
        }],
    };
    let schema = single_field_schema();
    let table = trivial_table();
    let result = exec.run(&pipeline, &table, &schema).await.unwrap();
    assert_eq!(result.completion, RunCompletion::Completed);
    assert_eq!(result.errors.len(), 0);
    assert!(result.last_durable_checkpoint.is_none());
}

#[tokio::test]
async fn run_fails_on_unknown_function() {
    let reg = FunctionRegistry::new();
    let exec = PipelineExecutor::new(reg);
    let pipeline = PipelineDefinition {
        pipeline_id: uuid::Uuid::now_v7(),
        version: 1,
        steps: vec![PipelineStep {
            step_id: uuid::Uuid::now_v7(),
            function_id: domain::FunctionId("nope".into()),
            inputs: vec![],
        }],
    };
    let err = exec
        .run(&pipeline, &trivial_table(), &single_field_schema())
        .await
        .unwrap_err();
    assert!(matches!(err, domain::PipelineError::UnknownFunction(_)));
}

#[tokio::test]
async fn resume_version_mismatch_is_rejected() {
    let mut reg = FunctionRegistry::new();
    reg.register(Arc::new(EchoScalar));
    let exec = PipelineExecutor::new(reg);
    let pipeline = PipelineDefinition {
        pipeline_id: uuid::Uuid::now_v7(),
        version: 2,
        steps: vec![],
    };
    let state = domain::PipelineRunState {
        run_id: uuid::Uuid::now_v7(),
        pipeline_id: pipeline.pipeline_id,
        pipeline_version: 1, // mismatch
        input_snapshot: domain::TableSnapshot {
            data_ref: domain::SnapshotRef::InMemory {
                data: trivial_table(),
            },
            row_count: 1,
            input_schema_hash: domain::Blake3Hash([0; 32]),
        },
        step_states: vec![],
        started_at: chrono::Utc::now(),
        last_updated: chrono::Utc::now(),
    };
    let loader = transform_engine::InMemorySnapshotLoader;
    let err = exec
        .resume(
            &pipeline,
            &single_field_schema(),
            state,
            &loader,
            domain::ResumeOptions::default(),
        )
        .await
        .unwrap_err();
    assert!(matches!(err, domain::PipelineError::VersionMismatch { .. }));
}

// Silence unused import warning.
#[allow(dead_code)]
fn _touch(_: StepInput) {}
