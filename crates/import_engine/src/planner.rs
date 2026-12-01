//! Normalization planner (read-only).

use domain::{Table, Value};
use rust_decimal::Decimal;

use crate::proposal::{NormalizationProposal, ProposalKind};

/// Proposes normalizations without mutating anything.
pub struct NormalizationPlanner;

impl NormalizationPlanner {
    /// Walks `table` and returns proposals (possibly empty).
    ///
    /// Phase 6 rules:
    /// - `Text` with leading/trailing whitespace → [`ProposalKind::TrimWhitespace`].
    /// - `Text` that parses as `i64` → [`ProposalKind::ParseInteger`].
    /// - `Text` that parses as `Decimal` → [`ProposalKind::ParseDecimal`].
    /// - `Text` that is empty or a common null marker → [`ProposalKind::UnifyNull`].
    pub fn plan(table: &Table) -> Vec<NormalizationProposal> {
        let mut out = Vec::new();
        for (r, row) in table.rows.iter().enumerate() {
            for (c, v) in row.values.iter().enumerate() {
                if let Value::Text(s) = v {
                    propose_for_text(r, c, s, &mut out);
                }
            }
        }
        out
    }
}

fn propose_for_text(r: usize, c: usize, s: &str, out: &mut Vec<NormalizationProposal>) {
    let trimmed = s.trim();
    let is_null_marker = matches!(
        trimmed.to_ascii_lowercase().as_str(),
        "" | "-" | "n/a" | "na" | "null" | "none"
    );
    if is_null_marker {
        out.push(NormalizationProposal {
            id: uuid::Uuid::now_v7(),
            row: r,
            col: c,
            original: Value::Text(s.to_string()),
            proposed: Value::Null,
            kind: ProposalKind::UnifyNull,
            confidence: 1.0,
        });
        return;
    }
    if trimmed != s {
        out.push(NormalizationProposal {
            id: uuid::Uuid::now_v7(),
            row: r,
            col: c,
            original: Value::Text(s.to_string()),
            proposed: Value::Text(trimmed.to_string()),
            kind: ProposalKind::TrimWhitespace,
            confidence: 1.0,
        });
    }
    if let Ok(i) = trimmed.parse::<i64>() {
        out.push(NormalizationProposal {
            id: uuid::Uuid::now_v7(),
            row: r,
            col: c,
            original: Value::Text(s.to_string()),
            proposed: Value::Integer(i),
            kind: ProposalKind::ParseInteger,
            confidence: 0.9,
        });
        return;
    }
    if let Ok(d) = trimmed.parse::<Decimal>() {
        out.push(NormalizationProposal {
            id: uuid::Uuid::now_v7(),
            row: r,
            col: c,
            original: Value::Text(s.to_string()),
            proposed: Value::Decimal(d),
            kind: ProposalKind::ParseDecimal,
            confidence: 0.9,
        });
    }
}
