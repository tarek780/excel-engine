//! AST.

use crate::token::Token;

/// A parsed expression.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    /// Literal value.
    Lit(domain::Value),
    /// Cell reference.
    Ref {
        /// Sheet name, if qualified.
        sheet: Option<String>,
        /// 0-based row.
        row: usize,
        /// 0-based col.
        col: usize,
    },
    /// Unary operation.
    Unary(UnaryOp, Box<Expr>),
    /// Binary operation.
    Binary(BinaryOp, Box<Expr>, Box<Expr>),
    /// Function call.
    Call(String, Vec<Expr>),
}

/// Unary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    /// Unary minus.
    Neg,
    /// Unary plus.
    Pos,
}

/// Binary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    /// `+`
    Add,
    /// `-`
    Sub,
    /// `*`
    Mul,
    /// `/`
    Div,
    /// `=`
    Eq,
}

impl From<Token> for Option<Expr> {
    fn from(_: Token) -> Self {
        None
    }
}
