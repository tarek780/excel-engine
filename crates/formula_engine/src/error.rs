//! Formula engine errors.

use thiserror::Error;

/// Errors raised while parsing or evaluating a formula.
#[derive(Debug, Error)]
pub enum FormulaError {
    /// Tokenizer failed.
    #[error("tokenize error: {0}")]
    Tokenize(String),
    /// Parser failed.
    #[error("parse error: {0}")]
    Parse(String),
    /// Unknown function.
    #[error("unknown function: {0}")]
    UnknownFunction(String),
    /// Unsupported operator.
    #[error("unsupported operator: {0}")]
    UnsupportedOperator(String),
    /// Range in formula (Cached-only per R-F2).
    #[error("range in formula (cached-only)")]
    Range,
    /// External reference.
    #[error("external reference: {0}")]
    ExternalReference(String),
    /// Division by zero.
    #[error("division by zero")]
    DivisionByZero,
    /// Domain error.
    #[error("domain error: {0}")]
    Domain(#[from] domain::DomainError),
}
