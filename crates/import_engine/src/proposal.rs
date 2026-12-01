//! Normalization proposals.

use domain::Value;
use serde::{Deserialize, Serialize};

/// A single proposed normalization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NormalizationProposal {
    /// Stable id.
    pub id: uuid::Uuid,
    /// 0-based row in the table.
    pub row: usize,
    /// 0-based column index in the table.
    pub col: usize,
    /// Original value.
    pub original: Value,
    /// Proposed normalized value.
    pub proposed: Value,
    /// What kind of normalization.
    pub kind: ProposalKind,
    /// Confidence in `[0.0, 1.0]`.
    pub confidence: f32,
}

/// Kind of normalization.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProposalKind {
    /// Trim leading/trailing whitespace.
    TrimWhitespace,
    /// Parse text as integer.
    ParseInteger,
    /// Parse text as decimal.
    ParseDecimal,
    /// Parse text as date.
    ParseDate,
    /// Lowercase a category string.
    LowercaseCategory,
    /// Empty string → `Null`.
    NullifyEmpty,
    /// Common null markers (`-`, `N/A`, `null`) → `Null`.
    UnifyNull,
}
