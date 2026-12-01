//! Excel engine — reads .xlsx via calamine and produces [`WorkbookReport`].
//!
//! Phase 3.
//!
//! # Layering
//! - [`WorkbookAnalyzer`] parses a workbook into a [`WorkbookReport`].
//! - [`CalamineProvider`] implements [`domain::CellReferenceProvider`]
//!   for the `formula_engine` to consume without depending on calamine.
//!
//! Per ARCHITECTURE §4 (excel_engine depends on `domain` only) and
//! D037 (no direct `excel_engine` ↔ `formula_engine` dependency).

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![warn(rust_2018_idioms)]

pub mod analyzer;
pub mod error;
pub mod provider;
pub mod report;

pub use analyzer::WorkbookAnalyzer;
pub use error::ExcelError;
pub use provider::CalamineProvider;
pub use report::{
    ColumnCandidate, FormulaCell, HeaderCandidate, NamedRange, NamedTable, SheetReport,
    WorkbookReport,
};
