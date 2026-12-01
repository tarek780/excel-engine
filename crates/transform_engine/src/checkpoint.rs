//! Checkpoint validation (D069).

use chrono::Utc;
use domain::{CheckpointError, PipelineRunState, SnapshotRef, ValidationFailure};

/// Compares the returned state against the input state per D069.
///
/// Returns the applied state and possibly-updated `last_durable_checkpoint`.
pub(crate) fn validate_and_apply(
    state: &mut PipelineRunState,
    returned: PipelineRunState,
    last_durable: &mut Option<PipelineRunState>,
) -> Result<(), CheckpointError> {
    // 1. Protected fields.
    if returned.run_id != state.run_id {
        return Err(protected("run_id"));
    }
    if returned.pipeline_id != state.pipeline_id {
        return Err(protected("pipeline_id"));
    }
    if returned.pipeline_version != state.pipeline_version {
        return Err(protected("pipeline_version"));
    }
    if returned.step_states != state.step_states {
        return Err(protected("step_states"));
    }
    if returned.started_at != state.started_at {
        return Err(protected("started_at"));
    }
    if returned.input_snapshot.row_count != state.input_snapshot.row_count {
        return Err(protected("input_snapshot.row_count"));
    }
    if returned.input_snapshot.input_schema_hash != state.input_snapshot.input_schema_hash {
        return Err(protected("input_snapshot.input_schema_hash"));
    }

    // 2. data_ref transition (D069).
    let from = state.input_snapshot.data_ref.clone();
    let to = returned.input_snapshot.data_ref.clone();
    if !is_valid_transition(&from, &to) {
        return Err(CheckpointError::Validation(
            ValidationFailure::InvalidDataRefTransition {
                from: format_ref(&from),
                to: format_ref(&to),
            },
        ));
    }

    // 3. last_updated (D069, R-Sn24).
    let now = Utc::now();
    let upper = now + chrono::Duration::seconds(60);
    if returned.last_updated < state.started_at {
        return Err(invalid_last_updated(
            returned.last_updated,
            "before started_at",
        ));
    }
    if returned.last_updated < state.last_updated {
        return Err(invalid_last_updated(
            returned.last_updated,
            "regression (before input last_updated)",
        ));
    }
    if returned.last_updated > upper {
        return Err(invalid_last_updated(
            returned.last_updated,
            "too far in the future",
        ));
    }

    // 4. Apply.
    state.input_snapshot.data_ref = returned.input_snapshot.data_ref;
    state.last_updated = returned.last_updated;
    if matches!(
        state.input_snapshot.data_ref,
        SnapshotRef::Repository { .. }
    ) {
        *last_durable = Some(state.clone());
    }
    Ok(())
}

fn protected(field: &str) -> CheckpointError {
    CheckpointError::Validation(ValidationFailure::ProtectedFieldModified {
        field: field.to_string(),
    })
}

fn invalid_last_updated(value: chrono::DateTime<Utc>, reason: &str) -> CheckpointError {
    CheckpointError::Validation(ValidationFailure::InvalidLastUpdated {
        value,
        reason: reason.to_string(),
    })
}

fn format_ref(r: &SnapshotRef) -> String {
    match r {
        SnapshotRef::InMemory { .. } => "InMemory".to_string(),
        SnapshotRef::Repository { snapshot_id } => format!("Repository({})", snapshot_id),
    }
}

fn is_valid_transition(from: &SnapshotRef, to: &SnapshotRef) -> bool {
    match (from, to) {
        (SnapshotRef::InMemory { .. }, SnapshotRef::Repository { .. }) => true,
        (
            SnapshotRef::Repository { snapshot_id: a },
            SnapshotRef::Repository { snapshot_id: b },
        ) => a == b,
        (SnapshotRef::Repository { .. }, SnapshotRef::InMemory { .. }) => false,
        (SnapshotRef::InMemory { data: a }, SnapshotRef::InMemory { data: b }) => {
            a.structural_eq(b)
        }
    }
}
