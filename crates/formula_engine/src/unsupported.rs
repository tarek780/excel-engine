//! Unsupported formula reporting.

/// Why a formula is unsupported.
#[derive(Debug, Clone, PartialEq)]
pub enum UnsupportedReason {
    /// Tokenizer/parser failure.
    ParseError(String),
    /// Range in formula (R-F2: Cached-only).
    RangeInFormula,
    /// Unknown function name.
    UnknownFunction(String),
    /// Unsupported operator (e.g. `^`, `%`, `<`).
    UnsupportedOperator(String),
    /// External workbook reference.
    ExternalReference(String),
    /// Structured reference (`Table[Col]`).
    StructuredReference,
}

/// A formula that could not be evaluated.
#[derive(Debug, Clone, PartialEq)]
pub struct UnsupportedFormula {
    /// The original formula text.
    pub formula: String,
    /// Why it was rejected.
    pub reason: UnsupportedReason,
}
