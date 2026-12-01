//! Top-level domain error.

/// Errors raised by domain operations.
#[derive(Debug, thiserror::Error)]
pub enum DomainError {
    /// A value is not valid for its declared type.
    #[error("invalid value: {0}")]
    InvalidValue(String),

    /// A schema is malformed (missing field, bad range, etc.).
    #[error("invalid schema: {0}")]
    InvalidSchema(String),

    /// A pipeline definition is malformed.
    #[error("invalid pipeline: {0}")]
    InvalidPipeline(String),

    /// A cell reference does not resolve.
    #[error("cell not found: sheet={sheet}, row={row}, col={col}")]
    CellNotFound {
        /// Sheet name.
        sheet: String,
        /// 0-based row index.
        row: usize,
        /// 0-based column index.
        col: usize,
    },

    /// Internal invariant violation.
    #[error("internal: {0}")]
    Internal(String),
}