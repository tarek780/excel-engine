//! Export engine — writes xlsx reports.
//!
//! Phase 9.
//!
//! Sheets written:
//! - `OutputSchema`
//! - `ResultTable`
//! - `Unsupported`
//! - `Errors`
//! - `Normalization`

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![warn(rust_2018_idioms)]

pub mod error;
pub mod exporter;
pub mod sheet;

pub use error::ExportError;
pub use exporter::{export, NormalizationRecord, UnsupportedRecord};