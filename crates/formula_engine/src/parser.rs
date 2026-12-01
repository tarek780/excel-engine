//! Pratt parser.

use crate::ast::{BinaryOp, Expr, UnaryOp};
use crate::error::FormulaError;
use crate::token::{Token, tokenize};
use domain::Value;

/// Parses a formula (without leading `=`) into an [`Expr`].
pub fn parse(formula: &str) -> Result<Expr, FormulaError> {
    let tokens = tokenize(formula)?;
    let mut p = Parser { tokens, pos: 0 };
    let e = p.parse_expr(0)?;
    if p.pos != p.tokens.len() {
        return Err(FormulaError::Parse(format!("trailing tokens at {}", p.pos)));
    }
    Ok(e)
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }
    fn bump(&mut self) -> Option<Token> {
        let t = self.tokens.get(self.pos).cloned();
        self.pos += 1;
        t
    }
    fn expect_punct(&mut self, c: char) -> Result<(), FormulaError> {
        match self.bump() {
            Some(Token::Punct(x)) if x == c => Ok(()),
            other => Err(FormulaError::Parse(format!(
                "expected '{}', got {:?}",
                c, other
            ))),
        }
    }

    fn parse_expr(&mut self, min_bp: u8) -> Result<Expr, FormulaError> {
        let mut lhs = self.parse_prefix()?;
        loop {
            let (op, bp, right_assoc) = match self.peek() {
                Some(Token::Punct('+')) => (BinaryOp::Add, 10, false),
                Some(Token::Punct('-')) => (BinaryOp::Sub, 10, false),
                Some(Token::Punct('*')) => (BinaryOp::Mul, 20, false),
                Some(Token::Punct('/')) => (BinaryOp::Div, 20, false),
                Some(Token::Punct('=')) => (BinaryOp::Eq, 5, false),
                _ => break,
            };
            if bp < min_bp {
                break;
            }
            self.bump();
            let next_bp = if right_assoc { bp } else { bp + 1 };
            let rhs = self.parse_expr(next_bp)?;
            lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_prefix(&mut self) -> Result<Expr, FormulaError> {
        match self.bump() {
            Some(Token::Punct('-')) => {
                Ok(Expr::Unary(UnaryOp::Neg, Box::new(self.parse_prefix()?)))
            }
            Some(Token::Punct('+')) => {
                Ok(Expr::Unary(UnaryOp::Pos, Box::new(self.parse_prefix()?)))
            }
            Some(Token::Punct('(')) => {
                let e = self.parse_expr(0)?;
                self.expect_punct(')')?;
                Ok(e)
            }
            Some(Token::Number(s)) => {
                if let Ok(i) = s.parse::<i64>() {
                    Ok(Expr::Lit(Value::Integer(i)))
                } else if let Ok(d) = s.parse::<rust_decimal::Decimal>() {
                    Ok(Expr::Lit(Value::Decimal(d)))
                } else {
                    Err(FormulaError::Parse(format!("bad number: {}", s)))
                }
            }
            Some(Token::String(s)) => Ok(Expr::Lit(Value::Text(s))),
            Some(Token::Ref { sheet, row, col }) => Ok(Expr::Ref { sheet, row, col }),
            Some(Token::Ident(name)) => {
                // Function call?
                if matches!(self.peek(), Some(Token::Punct('('))) {
                    self.bump();
                    let mut args = Vec::new();
                    if !matches!(self.peek(), Some(Token::Punct(')'))) {
                        loop {
                            args.push(self.parse_expr(0)?);
                            if matches!(self.peek(), Some(Token::Punct(','))) {
                                self.bump();
                                continue;
                            }
                            break;
                        }
                    }
                    self.expect_punct(')')?;
                    Ok(Expr::Call(name.to_ascii_uppercase(), args))
                } else {
                    // Bare identifier → could be boolean literal.
                    match name.to_ascii_uppercase().as_str() {
                        "TRUE" => Ok(Expr::Lit(Value::Boolean(true))),
                        "FALSE" => Ok(Expr::Lit(Value::Boolean(false))),
                        _ => Err(FormulaError::Parse(format!("unknown identifier: {}", name))),
                    }
                }
            }
            other => Err(FormulaError::Parse(format!(
                "unexpected token: {:?}",
                other
            ))),
        }
    }
}
