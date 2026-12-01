//! SQLite implementation of `domain::Repository`.

use std::str::FromStr;

use async_trait::async_trait;
use chrono::Utc;
use domain::{
    Blake3Hash, PipelineRunState, Repository, RepositoryError, SnapshotRef, StepState, Table,
    TableSnapshot, UserSchema,
};
use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;

use crate::encode::{
    RunStateRow, SnapshotRow, decode_hash, decode_step_states, decode_table, encode_hash,
    encode_step_states, encode_table,
};
use crate::error::sqlx_to_repo;

const MIGRATIONS: &str = include_str!("../migrations/0001_initial.sql");

/// SQLite-backed repository.
pub struct SqliteRepo {
    pool: SqlitePool,
}

impl SqliteRepo {
    /// Opens a connection pool.
    pub async fn connect(url: &str) -> Result<Self, crate::error::StorageError> {
        let pool = SqlitePoolOptions::new()
            .max_connections(4)
            .connect(url)
            .await?;
        Ok(Self { pool })
    }

    /// Runs migrations once.
    pub async fn migrate(&self) -> Result<(), crate::error::StorageError> {
        for stmt in MIGRATIONS
            .split(';')
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            sqlx::query(stmt).execute(&self.pool).await?;
        }
        Ok(())
    }

    /// Returns a reference to the underlying pool.
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }
}

#[async_trait]
impl Repository for SqliteRepo {
    async fn save_snapshot(
        &self,
        snapshot: &TableSnapshot,
        table: &Table,
    ) -> Result<(), RepositoryError> {
        let snapshot_id = match &snapshot.data_ref {
            SnapshotRef::Repository { snapshot_id } => *snapshot_id,
            SnapshotRef::InMemory { .. } => uuid::Uuid::now_v7(),
        };
        let data_json = encode_table(table)?;
        let hash = encode_hash(&snapshot.input_schema_hash);
        sqlx::query(
            "INSERT OR REPLACE INTO snapshots
             (snapshot_id, row_count, input_schema_hash, data_json, created_at)
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(snapshot_id.to_string())
        .bind(snapshot.row_count as i64)
        .bind(hash)
        .bind(data_json)
        .bind(Utc::now().to_rfc3339())
        .execute(&self.pool)
        .await
        .map_err(sqlx_to_repo)?;
        Ok(())
    }

    async fn load_snapshot(
        &self,
        snapshot_id: uuid::Uuid,
    ) -> Result<Option<Table>, RepositoryError> {
        let row: Option<SnapshotRow> =
            sqlx::query_as("SELECT * FROM snapshots WHERE snapshot_id = ?")
                .bind(snapshot_id.to_string())
                .fetch_optional(&self.pool)
                .await
                .map_err(sqlx_to_repo)?;
        match row {
            None => Ok(None),
            Some(r) => {
                let t = decode_table(&r.data_json)?;
                Ok(Some(t))
            }
        }
    }

    async fn save_run_state(
        &self,
        mut state: PipelineRunState,
    ) -> Result<PipelineRunState, RepositoryError> {
        let (snapshot_id, needs_snapshot) = match &state.input_snapshot.data_ref {
            SnapshotRef::InMemory { data } => {
                let sid = uuid::Uuid::now_v7();
                let data_json = encode_table(data)?;
                let hash = encode_hash(&state.input_snapshot.input_schema_hash);
                let mut tx = self.pool.begin().await.map_err(sqlx_to_repo)?;
                sqlx::query(
                    "INSERT INTO snapshots
                     (snapshot_id, row_count, input_schema_hash, data_json, created_at)
                     VALUES (?, ?, ?, ?, ?)",
                )
                .bind(sid.to_string())
                .bind(state.input_snapshot.row_count as i64)
                .bind(hash)
                .bind(data_json)
                .bind(Utc::now().to_rfc3339())
                .execute(&mut *tx)
                .await
                .map_err(sqlx_to_repo)?;
                tx.commit().await.map_err(sqlx_to_repo)?;
                (sid, true)
            }
            SnapshotRef::Repository { snapshot_id } => (*snapshot_id, false),
        };

        let exists: Option<(String,)> =
            sqlx::query_as("SELECT snapshot_id FROM snapshots WHERE snapshot_id = ?")
                .bind(snapshot_id.to_string())
                .fetch_optional(&self.pool)
                .await
                .map_err(sqlx_to_repo)?;
        if exists.is_none() {
            return Err(RepositoryError::SnapshotNotFound(snapshot_id));
        }

        let step_json = encode_step_states(&state.step_states)?;
        let hash = encode_hash(&state.input_snapshot.input_schema_hash);
        sqlx::query(
            "INSERT OR REPLACE INTO run_states
             (run_id, pipeline_id, pipeline_version, snapshot_id, row_count,
              input_schema_hash, step_states_json, started_at, last_updated)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(state.run_id.to_string())
        .bind(state.pipeline_id.to_string())
        .bind(state.pipeline_version as i64)
        .bind(snapshot_id.to_string())
        .bind(state.input_snapshot.row_count as i64)
        .bind(hash)
        .bind(step_json)
        .bind(state.started_at.to_rfc3339())
        .bind(state.last_updated.to_rfc3339())
        .execute(&self.pool)
        .await
        .map_err(sqlx_to_repo)?;

        if needs_snapshot {
            state.input_snapshot.data_ref = SnapshotRef::Repository { snapshot_id };
        }
        Ok(state)
    }

    async fn load_run_state(
        &self,
        run_id: uuid::Uuid,
    ) -> Result<Option<PipelineRunState>, RepositoryError> {
        let row: Option<RunStateRow> = sqlx::query_as("SELECT * FROM run_states WHERE run_id = ?")
            .bind(run_id.to_string())
            .fetch_optional(&self.pool)
            .await
            .map_err(sqlx_to_repo)?;
        let Some(r) = row else { return Ok(None) };
        let snapshot_id = uuid::Uuid::from_str(&r.snapshot_id)
            .map_err(|e| RepositoryError::Storage(e.to_string()))?;
        let input_schema_hash = decode_hash(&r.input_schema_hash)?;
        let step_states = decode_step_states(&r.step_states_json)?;
        let started_at = chrono::DateTime::parse_from_rfc3339(&r.started_at)
            .map_err(|e| RepositoryError::Storage(e.to_string()))?
            .with_timezone(&Utc);
        let last_updated = chrono::DateTime::parse_from_rfc3339(&r.last_updated)
            .map_err(|e| RepositoryError::Storage(e.to_string()))?
            .with_timezone(&Utc);
        Ok(Some(PipelineRunState {
            run_id,
            pipeline_id: uuid::Uuid::from_str(&r.pipeline_id)
                .map_err(|e| RepositoryError::Storage(e.to_string()))?,
            pipeline_version: r.pipeline_version as u32,
            input_snapshot: TableSnapshot {
                data_ref: SnapshotRef::Repository { snapshot_id },
                row_count: r.row_count as usize,
                input_schema_hash,
            },
            step_states,
            started_at,
            last_updated,
        }))
    }
}

// Silence unused imports.
#[allow(dead_code)]
fn _touch(_: &UserSchema, _: &Blake3Hash, _: &StepState) {}
