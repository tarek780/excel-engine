//! Storage errors.

use domain::RepositoryError;
use thiserror::Error;

/// Errors raised by storage.
#[derive(Debug, Error)]
pub enum StorageError {
    /// SQLx-level error.
    #[error("sqlx: {0}")]
    Sqlx(#[from] sqlx::Error),

    /// JSON encoding/decoding failure.
    #[error("encode: {0}")]
    Encode(String),

    /// A referenced id was not found.
    #[error("not found: {0}")]
    NotFound(uuid::Uuid),

    /// An invariant (e.g. FK) was violated.
    #[error("invariant: {0}")]
    Invariant(String),
}

impl From<StorageError> for RepositoryError {
    fn from(e: StorageError) -> Self {
        match e {
            StorageError::Sqlx(_) | StorageError::Encode(_) | StorageError::Invariant(_) => {
                RepositoryError::Storage(e.to_string())
            }
            StorageError::NotFound(id) => RepositoryError::RunNotFound(id),
        }
    }
}

/// Helper: converts a `sqlx::Error` into `RepositoryError::Storage`.
pub(crate) fn sqlx_to_repo(e: sqlx::Error) -> RepositoryError {
    RepositoryError::Storage(e.to_string())
}
