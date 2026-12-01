//! Approved-only adapter.

use std::collections::HashSet;

use domain::{Table, Value};

use crate::error::ImportError;
use crate::proposal::NormalizationProposal;

/// Applies only approved proposals.
pub struct DefaultAdapter;

impl DefaultAdapter {
    /// Applies every proposal whose id is in `approved`.
    ///
    /// Returns the new table and the list of applied proposal ids.
    /// The input table is not modified.
    pub fn apply(
        table: &Table,
        proposals: &[NormalizationProposal],
        approved: &HashSet<uuid::Uuid>,
    ) -> Result<(Table, Vec<uuid::Uuid>), ImportError> {
        // Validate that every approved id exists.
        for id in approved {
            if !proposals.iter().any(|p| p.id == *id) {
                return Err(ImportError::ProposalNotFound(*id));
            }
        }

        let mut out = table.clone();
        let mut applied = Vec::new();
        for p in proposals {
            if !approved.contains(&p.id) {
                continue;
            }
            let row = out.rows.get_mut(p.row).ok_or_else(|| {
                ImportError::InvalidProposal(format!("row {} out of range", p.row))
            })?;
            let cell = row.values.get_mut(p.col).ok_or_else(|| {
                ImportError::InvalidProposal(format!("col {} out of range", p.col))
            })?;
            // Only apply if the original still matches (defensive).
            if *cell != p.original {
                return Err(ImportError::InvalidProposal(format!(
                    "row {} col {}: original mismatch",
                    p.row, p.col
                )));
            }
            *cell = p.proposed.clone();
            applied.push(p.id);
        }
        Ok((out, applied))
    }
}
