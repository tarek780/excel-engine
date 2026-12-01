//! JSON encode/decode helpers.

use domain::{Blake3Hash, StepState, Table};
use serde::{Deserialize, Serialize};

use crate::error::StorageError;

/// Encodes a `Table` to JSON.
pub(crate) fn encode_table(t: &Table) -> Result<String, StorageError> {
    serde_json::to_string(t).map_err(|e| StorageError::Encode(e.to_string()))
}

/// Decodes a `Table` from JSON.
pub(crate) fn decode_table(s: &str) -> Result<Table, StorageError> {
    serde_json::from_str(s).map_err(|e| StorageError::Encode(e.to_string()))
}

/// Encodes `Vec<StepState>` to JSON.
pub(crate) fn encode_step_states(v: &[StepState]) -> Result<String, StorageError> {
    serde_json::to_string(v).map_err(|e| StorageError::Encode(e.to_string()))
}

/// Decodes `Vec<StepState>` from JSON.
pub(crate) fn decode_step_states(s: &str) -> Result<Vec<StepState>, StorageError> {
    serde_json::from_str(s).map_err(|e| StorageError::Encode(e.to_string()))
}

/// Encodes a `Blake3Hash` to a 32-byte blob.
pub(crate) fn encode_hash(h: &Blake3Hash) -> Vec<u8> {
    h.0.to_vec()
}

/// Decodes a 32-byte blob to a `Blake3Hash`.
pub(crate) fn decode_hash(b: &[u8]) -> Result<Blake3Hash, StorageError> {
    if b.len() != 32 {
        return Err(StorageError::Encode(format!(
            "expected 32 bytes, got {}",
            b.len()
        )));
    }
    let mut arr = [0u8; 32];
    arr.copy_from_slice(b);
    Ok(Blake3Hash(arr))
}

/// Row struct for `snapshots` SELECT.
#[derive(Debug, sqlx::FromRow)]
pub(crate) struct SnapshotRow {
    pub snapshot_id: String,
    pub row_count: i64,
    pub input_schema_hash: Vec<u8>,
    pub data_json: String,
    pub created_at: String,
}

/// Row struct for `run_states` SELECT.
#[derive(Debug, sqlx::FromRow)]
pub(crate) struct RunStateRow {
    pub run_id: String,
    pub pipeline_id: String,
    pub pipeline_version: i64,
    pub snapshot_id: String,
    pub row_count: i64,
    pub input_schema_hash: Vec<u8>,
    pub step_states_json: String,
    pub started_at: String,
    pub last_updated: String,
}

/// Internal representation of a decoded `PipelineRunState`.
pub(crate) struct DecodedState {
    pub run_id: uuid::Uuid,
    pub pipeline_id: uuid::Uuid,
    pub pipeline_version: u32,
    pub snapshot_id: uuid::Uuid,
    pub row_count: usize,
    pub input_schema_hash: Blake3Hash,
    pub step_states: Vec<StepState>,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub last_updated: chrono::DateTime<chrono::Utc>,
}

#[allow(dead_code)]
#[derive(Serialize, Deserialize)]
struct _Unused {}
