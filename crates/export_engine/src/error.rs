//! Export errors.

use thiserror::Error;

/// Errors raised by the export engine.
#[derive(Debug, Error)]
pub enum ExportError {
    /// I/O failure.
    #[error("io: {0}")]
    Io(#[from] std::io::Error),

    /// `rust_xlsxwriter` failure.
    #[error("xlsx: {0}")]
    Xlsx(#[from] rust_xlsxwriter::XlsxError),

    /// Invalid input.
    #[error("invalid: {0}")]
    Invalid(String),
}