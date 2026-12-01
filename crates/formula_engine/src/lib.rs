//! Formula engine — evaluates a subset of Excel formulas against a
//! [`domain::CellReferenceProvider`].
//!
//! Phase 4.
//!
//! # Supported (R-F2)
//! - Operators: `+ - * /`, `=`
//! - Functions: ROUND, ROUNDUP, ROUNDDOWN, IF, IFERROR, IFNA,
//!   SUM, COUNT, COUNTA, COUNTBLANK, AVERAGE, MIN, MAX
//! - References: `A1`, `Sheet!A1` (single cells only)
//!
//! # Not supported
//! - Ranges (`A1:B10`): handled as Cached-only by the caller (R-F2).
//! - Any other operator (`^ % <> < > <= >=`), function, or external ref.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![warn(rust_2018_idioms)]

pub mod ast;
pub mod error;
pub mod eval;
pub mod parser;
pub mod token;
pub mod unsupported;

pub use ast::{BinaryOp, Expr, UnaryOp};
pub use error::FormulaError;
pub use eval::{EvalOutcome, FormulaEvaluator};
pub use parser::parse;
pub use token::{Token, tokenize};
pub use unsupported::{UnsupportedFormula, UnsupportedReason};
