//! Errors raised by the Excel engine.

use thiserror::Error;

/// Errors raised by [`crate::WorkbookAnalyzer`] and [`crate::CalamineProvider`].
#[derive(Debug, Error)]
pub enum ExcelError {
    /// I/O failure while opening the workbook.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    /// Calamine failed to parse the workbook.
    #[error("calamine error: {0}")]
    Calamine(#[from] calamine::Error),

    /// The requested sheet is not present.
    #[error("sheet not found: {0}")]
    SheetNotFound(String),

    /// A range or coordinate is malformed.
    #[error("invalid range: {0}")]
    InvalidRange(String),

    /// A domain-level invariant failed (rare; indicates a bug).
    #[error("domain error: {0}")]
    Domain(#[from] domain::DomainError),
}
