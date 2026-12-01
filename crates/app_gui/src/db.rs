//! SQLite persistence for uploads + operations.

use std::path::Path;
use std::sync::Arc;

use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;

use crate::state::{ColumnInfo, OperationSpec};

/// Handle to the app database.
#[derive(Clone, Debug)]
pub struct AppDb {
    pool: SqlitePool,
}

impl AppDb {
    /// Opens (or creates) the database at `path`.
    pub async fn open(path: &Path) -> Result<Self, sqlx::Error> {
        let url = format!("sqlite://{}?mode=rwc", path.display());
        let pool = SqlitePoolOptions::new()
            .max_connections(4)
            .connect(&url)
            .await?;
        let db = Self { pool };
        db.migrate().await?;
        Ok(db)
    }

    async fn migrate(&self) -> Result<(), sqlx::Error> {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS uploads (
                id TEXT PRIMARY KEY,
                filename TEXT NOT NULL,
                uploaded_at TEXT NOT NULL,
                columns_json TEXT NOT NULL
            )",
        )
        .execute(&self.pool)
        .await?;
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS operations (
                id TEXT PRIMARY KEY,
                upload_id TEXT NOT NULL,
                seq INTEGER NOT NULL,
                kind TEXT NOT NULL,
                columns_json TEXT NOT NULL,
                output_name TEXT NOT NULL,
                FOREIGN KEY (upload_id) REFERENCES uploads(id)
            )",
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Saves a new upload + returns its id.
    pub async fn save_upload(
        &self,
        filename: &str,
        columns: &[ColumnInfo],
    ) -> Result<String, sqlx::Error> {
        let id = uuid::Uuid::now_v7().to_string();
        let cols_json = serde_json::to_string(columns).unwrap_or_else(|_| "[]".into());
        sqlx::query(
            "INSERT INTO uploads (id, filename, uploaded_at, columns_json)
             VALUES (?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(filename)
        .bind(chrono::Utc::now().to_rfc3339())
        .bind(&cols_json)
        .execute(&self.pool)
        .await?;
        Ok(id)
    }

    /// Replaces all operations for `upload_id`.
    pub async fn save_operations(
        &self,
        upload_id: &str,
        ops: &[OperationSpec],
    ) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM operations WHERE upload_id = ?")
            .bind(upload_id)
            .execute(&self.pool)
            .await?;
        for (i, op) in ops.iter().enumerate() {
            let id = uuid::Uuid::now_v7().to_string();
            let cols_json = serde_json::to_string(&op.columns).unwrap_or_else(|_| "[]".into());
            sqlx::query(
                "INSERT INTO operations
                 (id, upload_id, seq, kind, columns_json, output_name)
                 VALUES (?, ?, ?, ?, ?, ?)",
            )
            .bind(&id)
            .bind(upload_id)
            .bind(i as i64)
            .bind(op.kind.function_id())
            .bind(&cols_json)
            .bind(&op.output_name)
            .execute(&self.pool)
            .await?;
        }
        Ok(())
    }
}

/// Convenience: returns `Arc<AppDb>`.
pub async fn open_shared(path: &Path) -> Result<Arc<AppDb>, sqlx::Error> {
    Ok(Arc::new(AppDb::open(path).await?))
}
