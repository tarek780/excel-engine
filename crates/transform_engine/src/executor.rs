//! Pipeline executor.

use chrono::Utc;
use domain::{
    Blake3Hash, CheckpointSink, OutputSchema, PipelineDefinition, PipelineError, PipelineRunState,
    ResumeOptions, SnapshotError, SnapshotLoader, StepError, StepOutputValue, StepState,
    StepStatus, Table, TableSnapshot, UserSchema,
};
use serde::Serialize;

use crate::checkpoint::validate_and_apply;
use crate::error::TransformError;
use crate::function::{FunctionContext, FunctionResult};
use crate::registry::FunctionRegistry;
use crate::result::{PipelineRunResult, RunCompletion};
use crate::resume::{ResumeAction, ResumePlan};

/// Executes a [`PipelineDefinition`].
pub struct PipelineExecutor {
    registry: FunctionRegistry,
}

impl PipelineExecutor {
    /// Creates a new executor.
    pub fn new(registry: FunctionRegistry) -> Self {
        Self { registry }
    }

    /// Runs `pipeline` on `input` (no checkpoints).
    pub async fn run(
        &self,
        pipeline: &PipelineDefinition,
        input: &Table,
        input_schema: &UserSchema,
    ) -> Result<PipelineRunResult, PipelineError> {
        self.validate_pipeline(pipeline)?;
        let state = self.fresh_state(pipeline, input, input_schema)?;
        let plan = ResumePlan {
            actions: vec![ResumeAction::ReRun; pipeline.steps.len()],
        };
        self.execute(
            state,
            pipeline,
            input_schema,
            Some(input),
            &plan,
            None,
            None,
        )
        .await
    }

    /// Runs `pipeline` with durable checkpoints.
    pub async fn run_with_checkpoints(
        &self,
        pipeline: &PipelineDefinition,
        input: &Table,
        input_schema: &UserSchema,
        sink: &dyn CheckpointSink,
    ) -> Result<PipelineRunResult, PipelineError> {
        self.validate_pipeline(pipeline)?;
        let state = self.fresh_state(pipeline, input, input_schema)?;
        let plan = ResumePlan {
            actions: vec![ResumeAction::ReRun; pipeline.steps.len()],
        };
        self.execute(
            state,
            pipeline,
            input_schema,
            Some(input),
            &plan,
            Some(sink),
            None,
        )
        .await
    }

    /// Resumes `state` (no checkpoints).
    pub async fn resume(
        &self,
        pipeline: &PipelineDefinition,
        input_schema: &UserSchema,
        state: PipelineRunState,
        snapshot_loader: &dyn SnapshotLoader,
        options: ResumeOptions,
    ) -> Result<PipelineRunResult, PipelineError> {
        self.validate_pipeline(pipeline)?;
        self.check_resume_version(pipeline, &state)?;
        let input = snapshot_loader
            .load(&state.input_snapshot.data_ref)
            .await
            .map_err(PipelineError::SnapshotUnavailable)?;
        let plan = ResumePlan::build(&state, pipeline, &options);
        let initial_durable = if matches!(
            state.input_snapshot.data_ref,
            domain::SnapshotRef::Repository { .. }
        ) {
            Some(state.clone())
        } else {
            None
        };
        self.execute(
            state,
            pipeline,
            input_schema,
            Some(&input),
            &plan,
            None,
            initial_durable,
        )
        .await
    }

    /// Resumes `state` with durable checkpoints.
    pub async fn resume_with_checkpoints(
        &self,
        pipeline: &PipelineDefinition,
        input_schema: &UserSchema,
        state: PipelineRunState,
        snapshot_loader: &dyn SnapshotLoader,
        options: ResumeOptions,
        sink: &dyn CheckpointSink,
    ) -> Result<PipelineRunResult, PipelineError> {
        self.validate_pipeline(pipeline)?;
        self.check_resume_version(pipeline, &state)?;
        let input = snapshot_loader
            .load(&state.input_snapshot.data_ref)
            .await
            .map_err(PipelineError::SnapshotUnavailable)?;
        let plan = ResumePlan::build(&state, pipeline, &options);
        let initial_durable = if matches!(
            state.input_snapshot.data_ref,
            domain::SnapshotRef::Repository { .. }
        ) {
            Some(state.clone())
        } else {
            None
        };
        self.execute(
            state,
            pipeline,
            input_schema,
            Some(&input),
            &plan,
            Some(sink),
            initial_durable,
        )
        .await
    }

    fn check_resume_version(
        &self,
        pipeline: &PipelineDefinition,
        state: &PipelineRunState,
    ) -> Result<(), PipelineError> {
        if state.pipeline_id != pipeline.pipeline_id || state.pipeline_version != pipeline.version {
            return Err(PipelineError::VersionMismatch {
                expected: pipeline.version,
                got: state.pipeline_version,
            });
        }
        Ok(())
    }

    fn validate_pipeline(&self, pipeline: &PipelineDefinition) -> Result<(), PipelineError> {
        for step in &pipeline.steps {
            if self.registry.get(&step.function_id).is_none() {
                return Err(PipelineError::UnknownFunction(step.function_id.clone()));
            }
        }
        Ok(())
    }

    fn fresh_state(
        &self,
        pipeline: &PipelineDefinition,
        input: &Table,
        input_schema: &UserSchema,
    ) -> Result<PipelineRunState, PipelineError> {
        let hash = schema_hash(input_schema)?;
        let now = Utc::now();
        let step_states: Vec<StepState> = pipeline
            .steps
            .iter()
            .enumerate()
            .map(|(i, s)| StepState {
                step_index: i,
                step_id: s.step_id,
                status: StepStatus::NotStarted,
                outputs: Vec::new(),
                error: None,
            })
            .collect();
        Ok(PipelineRunState {
            run_id: uuid::Uuid::now_v7(),
            pipeline_id: pipeline.pipeline_id,
            pipeline_version: pipeline.version,
            input_snapshot: TableSnapshot {
                data_ref: domain::SnapshotRef::InMemory {
                    data: input.clone(),
                },
                row_count: input.rows.len(),
                input_schema_hash: hash,
            },
            step_states,
            started_at: now,
            last_updated: now,
        })
    }

    /// Resolves step inputs into a flat `Vec<Value>`.
    ///
    /// - `Literal(v)` → `v`.
    /// - `ColumnRef(col)` → every value in that column, in row order.
    /// - `StepResult(id)` → first output of the referenced step
    ///   (only `Scalar`, `Column`, `Row` are supported; `Table` is skipped).
    fn resolve_inputs(
        &self,
        inputs: &[domain::StepInput],
        table: &domain::Table,
    ) -> Vec<domain::Value> {
        let mut out = Vec::new();
        for inp in inputs {
            match inp {
                domain::StepInput::Literal(v) => out.push(v.clone()),
                domain::StepInput::ColumnRef(col) => {
                    let idx = match col {
                        domain::ColumnRef::ByIndex(i) => Some(*i),
                        domain::ColumnRef::ByLetter(l) => letter_to_index(l),
                        domain::ColumnRef::ByHeaderName(name) => {
                            table.columns.iter().position(|c| &c.name == name)
                        }
                    };
                    if let Some(idx) = idx {
                        for row in &table.rows {
                            if let Some(v) = row.values.get(idx) {
                                out.push(v.clone());
                            }
                        }
                    }
                }
                domain::StepInput::StepResult(_id) => {
                    // Post-MVP: look up in `state.step_states`.
                    // For now, ignore.
                }
            }
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    async fn execute(
        &self,
        mut state: PipelineRunState,
        pipeline: &PipelineDefinition,
        input_schema: &UserSchema,
        input: Option<&Table>,
        plan: &ResumePlan,
        sink: Option<&dyn CheckpointSink>,
        mut last_durable: Option<PipelineRunState>,
    ) -> Result<PipelineRunResult, PipelineError> {
        let input = match input {
            Some(t) => t.clone(),
            None => match &state.input_snapshot.data_ref {
                domain::SnapshotRef::InMemory { data } => data.clone(),
                domain::SnapshotRef::Repository { .. } => {
                    return Err(PipelineError::SnapshotUnavailable(SnapshotError::Storage(
                        "resume requires snapshot_loader".into(),
                    )));
                }
            },
        };

        let mut current_table = input;
        let mut completion = RunCompletion::Completed;
        let mut errors: Vec<StepError> = Vec::new();
        let mut last_valid_table: Option<Table> = None;

        for (i, step) in pipeline.steps.iter().enumerate() {
            if plan.actions[i] == ResumeAction::Skip {
                if let Some(StepOutputValue::Table(t)) = state.step_states[i].outputs.first() {
                    current_table = t.clone();
                    last_valid_table = Some(t.clone());
                }
                continue;
            }

            // ===== Before-step =====
            state.step_states[i].status = StepStatus::Running;
            state.step_states[i].outputs.clear();
            state.step_states[i].error = None;
            state.last_updated = Utc::now();

            if let Some(sink) = sink {
                match sink.on_step_checkpoint(&state).await {
                    Ok(returned) => {
                        // Validation failure → normal-path error (D071).
                        validate_and_apply(&mut state, returned, &mut last_durable)
                            .map_err(PipelineError::CheckpointFailed)?;
                    }
                    Err(e) => {
                        return Err(PipelineError::CheckpointFailed(e));
                    }
                }
            }

            let f = self.registry.get(&step.function_id).unwrap();
            // Resolve literal inputs (Phase 11: literals only; ColumnRef/StepResult

            // resolution is post-MVP).

            let resolved = self.resolve_inputs(&step.inputs, &current_table);

            let ctx = FunctionContext {
                inputs: &resolved,
                table: Some(&current_table),
            };

            let result = f.execute(&ctx).await;

            match result {
                Ok(FunctionResult::Scalar(v)) => {
                    state.step_states[i].status = StepStatus::Completed;
                    state.step_states[i].outputs = vec![StepOutputValue::Scalar(v)];
                    state.last_updated = Utc::now();
                    if let Some(sink) = sink {
                        let outcome = self
                            .after_step_checkpoint(&mut state, sink, &mut last_durable)
                            .await;
                        if let Err(e) = outcome {
                            return Err(PipelineError::CheckpointFailed(e));
                        }
                    }
                }
                Ok(FunctionResult::Row(r)) => {
                    state.step_states[i].status = StepStatus::Completed;
                    state.step_states[i].outputs = vec![StepOutputValue::Row(r)];
                    state.last_updated = Utc::now();
                    if let Some(sink) = sink {
                        let outcome = self
                            .after_step_checkpoint(&mut state, sink, &mut last_durable)
                            .await;
                        if let Err(e) = outcome {
                            return Err(PipelineError::CheckpointFailed(e));
                        }
                    }
                }
                Ok(FunctionResult::Column(c)) => {
                    state.step_states[i].status = StepStatus::Completed;
                    state.step_states[i].outputs = vec![StepOutputValue::Column(c)];
                    state.last_updated = Utc::now();
                    if let Some(sink) = sink {
                        let outcome = self
                            .after_step_checkpoint(&mut state, sink, &mut last_durable)
                            .await;
                        if let Err(e) = outcome {
                            return Err(PipelineError::CheckpointFailed(e));
                        }
                    }
                }
                Ok(FunctionResult::Table(t)) => {
                    last_valid_table = Some(t.clone());
                    current_table = t.clone();
                    state.step_states[i].status = StepStatus::Completed;
                    state.step_states[i].outputs = vec![StepOutputValue::Table(t)];
                    state.last_updated = Utc::now();
                    if let Some(sink) = sink {
                        let outcome = self
                            .after_step_checkpoint(&mut state, sink, &mut last_durable)
                            .await;
                        if let Err(e) = outcome {
                            return Err(PipelineError::CheckpointFailed(e));
                        }
                    }
                }
                Err(TransformError::Catastrophic(msg)) => {
                    // D071: Catastrophic operation order.
                    state.step_states[i].status = StepStatus::Failed;
                    let err = StepError {
                        function_id: step.function_id.clone(),
                        message: msg,
                        inputs: vec![],
                    };
                    state.step_states[i].error = Some(err.clone());
                    errors.push(err);
                    state.last_updated = Utc::now();
                    completion = RunCompletion::Aborted;

                    // ONE sink call, no retry (D072).
                    if let Some(sink) = sink {
                        if let Ok(returned) = sink.on_step_checkpoint(&state).await {
                            let _ = validate_and_apply(&mut state, returned, &mut last_durable);
                        }
                    }
                    break;
                }
                Err(e) => {
                    state.step_states[i].status = StepStatus::Failed;
                    let err = StepError {
                        function_id: step.function_id.clone(),
                        message: e.to_string(),
                        inputs: vec![],
                    };
                    state.step_states[i].error = Some(err.clone());
                    errors.push(err);
                    state.last_updated = Utc::now();
                    completion = RunCompletion::PartiallyCompleted;

                    // Normal-path after-step checkpoint.
                    if let Some(sink) = sink {
                        match sink.on_step_checkpoint(&state).await {
                            Ok(returned) => {
                                if let Err(e) =
                                    validate_and_apply(&mut state, returned, &mut last_durable)
                                {
                                    return Err(PipelineError::CheckpointFailed(e));
                                }
                            }
                            Err(e) => return Err(PipelineError::CheckpointFailed(e)),
                        }
                    }
                    break;
                }
            }
        }

        let signatures = self.registry.signatures();
        let output_schema = OutputSchema::derive(input_schema, pipeline, &signatures)
            .map_err(|e| PipelineError::InvalidPipeline(e.to_string()))?;

        Ok(PipelineRunResult {
            state,
            last_durable_checkpoint: last_durable,
            output_schema,
            result_table: last_valid_table,
            unsupported: Vec::new(),
            errors,
            completion,
        })
    }

    async fn after_step_checkpoint(
        &self,
        state: &mut PipelineRunState,
        sink: &dyn CheckpointSink,
        last_durable: &mut Option<PipelineRunState>,
    ) -> Result<(), domain::CheckpointError> {
        match sink.on_step_checkpoint(state).await {
            Ok(returned) => validate_and_apply(state, returned, last_durable),
            Err(e) => Err(e),
        }
    }
}

fn schema_hash(schema: &UserSchema) -> Result<Blake3Hash, PipelineError> {
    #[derive(Serialize)]
    struct H<'a> {
        version: u32,
        fields: &'a [domain::Field],
    }
    let h = H {
        version: schema.version,
        fields: &schema.fields,
    };
    let bytes = serde_json::to_vec(&h)
        .map_err(|e| PipelineError::InvalidPipeline(format!("schema hash: {}", e)))?;
    Ok(Blake3Hash(*blake3::hash(&bytes).as_bytes()))
}

fn letter_to_index(s: &str) -> Option<usize> {
    if s.is_empty() {
        return None;
    }
    let mut col = 0usize;
    for c in s.chars() {
        let c = c.to_ascii_uppercase();
        if !c.is_ascii_alphabetic() {
            return None;
        }
        col = col * 26 + (c as usize - 'A' as usize + 1);
    }
    Some(col - 1)
}
