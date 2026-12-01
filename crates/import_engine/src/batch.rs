//! Import batch record.

use chrono::{DateTime, Utc};
use domain::Blake3Hash;
use serde::{Deserialize, Serialize};

/// Record of one import.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImportBatch {
    /// Batch id.
    pub batch_id: uuid::Uuid,
    /// Path of the source file.
    pub source_path: String,
    /// BLAKE3 hash of the source file.
    pub file_hash: Blake3Hash,
    /// When the import happened.
    pub imported_at: DateTime<Utc>,
    /// Number of rows imported.
    pub row_count: usize,
    /// Ids of approved (and applied) normalizations.
    pub approved_normalizations: Vec<uuid::Uuid>,
    /// Non-fatal warnings.
    pub warnings: Vec<String>,
}

impl ImportBatch {
    /// Creates a new batch record.
    pub fn new(
        source_path: impl Into<String>,
        file_hash: Blake3Hash,
        row_count: usize,
        approved_normalizations: Vec<uuid::Uuid>,
        warnings: Vec<String>,
    ) -> Self {
        Self {
            batch_id: uuid::Uuid::now_v7(),
            source_path: source_path.into(),
            file_hash,
            imported_at: Utc::now(),
            row_count,
            approved_normalizations,
            warnings,
        }
    }
}
