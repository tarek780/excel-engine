
//! Artifacts and lineage (R-L1..R-L4, D028, D029).

use serde::{Deserialize, Serialize};

use crate::value::{DataType, Value, ValueResolution};

/// A managed copy of an original file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SourceArtifact {
    /// Stable id.
    pub source_id: uuid::Uuid,
    /// Path of the user's original file (reference only).
    pub original_path: String,
    /// Authoritative managed copy path.
    pub stored_path: String,
    /// BLAKE3 hash of the original file.
    pub hash: crate::snapshot::Blake3Hash,
    /// When the file was ingested.
    pub ingested_at: chrono::DateTime<chrono::Utc>,
}

/// Retention policy for a [`SourceArtifact`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RetentionPolicy {
    /// Never delete.
    KeepForever,
    /// Delete after N days.
    DeleteAfterDays(u32),
    /// Delete when no runs reference it.
    DeleteWhenNoRuns,
    /// Keep until the user explicitly deletes.
    KeepUntilUserDeletes,
}

/// Per-row lineage record (D029).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RowLineage {
    /// Import batch id.
    pub batch_id: uuid::Uuid,
    /// Source artifact id.
    pub source_id: uuid::Uuid,
    /// 0-based row index inside the source.
    pub source_row_index: usize,
    /// Per-field provenance (only populated for Cached/Evaluated/Normalized).
    pub field_sources: Vec<FieldSource>,
}

/// Provenance for one field (D029).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FieldSource {
    /// Field id.
    pub field_id: uuid::Uuid,
    /// Source sheet.
    pub sheet: String,
    /// 0-based row.
    pub row: usize,
    /// 0-based col.
    pub col: usize,
    /// Original value.
    pub original_value: Value,
    /// How the value was resolved.
    pub resolution: ValueResolution,
    /// Declared field type at resolution time.
    pub data_type: DataType,
}