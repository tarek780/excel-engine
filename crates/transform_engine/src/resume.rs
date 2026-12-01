//! Resume planning (D063, D066).

use std::collections::{HashMap, HashSet};

use domain::{PipelineDefinition, PipelineRunState, ResumeOptions, StepInput, StepStatus};

/// What to do with a step during resume.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ResumeAction {
    ReRun,
    Skip,
}

/// Per-step resume plan.
pub(crate) struct ResumePlan {
    pub(crate) actions: Vec<ResumeAction>,
}

impl ResumePlan {
    /// Builds a plan from the persisted state.
    pub(crate) fn build(
        state: &PipelineRunState,
        pipeline: &PipelineDefinition,
        opts: &ResumeOptions,
    ) -> Self {
        // 1. Initial actions per D063.
        let mut actions: Vec<ResumeAction> = state
            .step_states
            .iter()
            .map(|s| match s.status {
                StepStatus::Completed => ResumeAction::Skip,
                StepStatus::NotStarted => ResumeAction::ReRun,
                StepStatus::Running => ResumeAction::ReRun,
                StepStatus::Failed => {
                    if opts.retry_failed {
                        ResumeAction::ReRun
                    } else {
                        ResumeAction::Skip
                    }
                }
                StepStatus::Skipped => {
                    if opts.retry_skipped {
                        ResumeAction::ReRun
                    } else {
                        ResumeAction::Skip
                    }
                }
            })
            .collect();

        // 2. D066: for each ReRun step, mark its dependents as ReRun.
        let mut dependents: HashMap<uuid::Uuid, Vec<usize>> = HashMap::new();
        for (i, step) in pipeline.steps.iter().enumerate() {
            for input in &step.inputs {
                if let StepInput::StepResult(dep_id) = input {
                    dependents.entry(*dep_id).or_default().push(i);
                }
            }
        }
        let mut changed = true;
        while changed {
            changed = false;
            let mut seen: HashSet<usize> = HashSet::new();
            let mut queue: Vec<usize> = (0..actions.len())
                .filter(|&i| actions[i] == ResumeAction::ReRun)
                .collect();
            while let Some(i) = queue.pop() {
                if !seen.insert(i) {
                    continue;
                }
                let step_id = pipeline.steps[i].step_id;
                if let Some(deps) = dependents.get(&step_id) {
                    for &d in deps {
                        if actions[d] != ResumeAction::ReRun {
                            actions[d] = ResumeAction::ReRun;
                            changed = true;
                            queue.push(d);
                        }
                    }
                }
            }
        }

        ResumePlan { actions }
    }
}
