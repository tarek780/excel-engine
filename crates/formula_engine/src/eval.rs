//! Evaluator.

use std::collections::HashMap;
use std::sync::Mutex;

use domain::{CellReferenceProvider, Value, ValueResolution};
use rust_decimal::Decimal;
use rust_decimal::prelude::{FromPrimitive, ToPrimitive};

use crate::ast::{BinaryOp, Expr, UnaryOp};
use crate::error::FormulaError;
use crate::parser::parse;
use crate::unsupported::{UnsupportedFormula, UnsupportedReason};

/// Result of evaluating a formula.
#[derive(Debug, Clone)]
pub struct EvalOutcome {
    /// Computed value.
    pub value: Value,
    /// Resolution tag.
    pub resolution: ValueResolution,
    /// If unsupported, why.
    pub unsupported: Option<UnsupportedFormula>,
}

/// Evaluator for one formula at a time.
pub struct FormulaEvaluator<P: CellReferenceProvider> {
    provider: P,
}

impl<P: CellReferenceProvider> FormulaEvaluator<P> {
    /// Creates a new evaluator.
    pub fn new(provider: P) -> Self {
        Self { provider }
    }

    /// Evaluates `formula` in `sheet`.
    ///
    /// The caller is expected to try `CellData.cached` first (R-F3, D023);
    /// this method does not consult cached values.
    pub async fn evaluate(&self, formula: &str, sheet: &str) -> EvalOutcome {
        let trimmed = formula.trim_start_matches('=');
        let ast = match parse(trimmed) {
            Ok(a) => a,
            Err(e) => {
                return EvalOutcome {
                    value: Value::Null,
                    resolution: ValueResolution::Unsupported,
                    unsupported: Some(UnsupportedFormula {
                        formula: formula.to_string(),
                        reason: reason_from_error(&e),
                    }),
                };
            }
        };
        let ctx = EvalCtx {
            provider: &self.provider,
            sheet,
            cache: Mutex::new(HashMap::new()),
        };
        match ctx.eval(&ast).await {
            Ok(v) => EvalOutcome {
                value: v,
                resolution: ValueResolution::Evaluated,
                unsupported: None,
            },
            Err(e) => EvalOutcome {
                value: Value::Null,
                resolution: ValueResolution::Unsupported,
                unsupported: Some(UnsupportedFormula {
                    formula: formula.to_string(),
                    reason: reason_from_error(&e),
                }),
            },
        }
    }
}

fn reason_from_error(e: &FormulaError) -> UnsupportedReason {
    match e {
        FormulaError::Range => UnsupportedReason::RangeInFormula,
        FormulaError::UnknownFunction(n) => UnsupportedReason::UnknownFunction(n.clone()),
        FormulaError::UnsupportedOperator(o) => UnsupportedReason::UnsupportedOperator(o.clone()),
        FormulaError::ExternalReference(s) => UnsupportedReason::ExternalReference(s.clone()),
        FormulaError::Tokenize(_) | FormulaError::Parse(_) => {
            UnsupportedReason::ParseError(e.to_string())
        }
        FormulaError::DivisionByZero => UnsupportedReason::ParseError("division by zero".into()),
        FormulaError::Domain(d) => UnsupportedReason::ParseError(d.to_string()),
    }
}

struct EvalCtx<'a, P: CellReferenceProvider> {
    provider: &'a P,
    sheet: &'a str,
    cache: Mutex<HashMap<(String, usize, usize), Value>>,
}

impl<'a, P: CellReferenceProvider> EvalCtx<'a, P> {
    /// Evaluates `e`.
    ///
    /// Boxed because `eval` ↔ `call` are mutually recursive async fns,
    /// which Rust cannot compile without an explicit box (E0733).
    fn eval<'b>(
        &'b self,
        e: &'b Expr,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Value, FormulaError>> + Send + 'b>>
    {
        Box::pin(async move {
            match e {
                Expr::Lit(v) => Ok(v.clone()),
                Expr::Ref { sheet, row, col } => {
                    let target = sheet.clone().unwrap_or_else(|| self.sheet.to_string());
                    let key = (target.clone(), *row, *col);
                    {
                        let g = self.cache.lock().expect("cache poisoned");
                        if let Some(v) = g.get(&key).cloned() {
                            return Ok(v);
                        }
                    }
                    let cell = self
                        .provider
                        .get_cell(&target, *row, *col)
                        .await?
                        .map(|c| c.raw)
                        .unwrap_or(Value::Null);
                    {
                        let mut g = self.cache.lock().expect("cache poisoned");
                        g.insert(key, cell.clone());
                    }
                    Ok(cell)
                }
                Expr::Unary(op, inner) => {
                    let v = self.eval(inner).await?;
                    match op {
                        UnaryOp::Neg => neg(&v),
                        UnaryOp::Pos => Ok(v),
                    }
                }
                Expr::Binary(op, a, b) => {
                    let va = self.eval(a).await?;
                    let vb = self.eval(b).await?;
                    binary(*op, &va, &vb)
                }
                Expr::Call(name, args) => self.call(name, args).await,
            }
        })
    }

    fn call<'b>(
        &'b self,
        name: &'b str,
        args: &'b [Expr],
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Value, FormulaError>> + Send + 'b>>
    {
        Box::pin(async move {
            match name {
                "SUM" => {
                    let mut sum = Decimal::ZERO;
                    let mut any = false;
                    for a in args {
                        let v = self.eval(a).await?;
                        if let Some(d) = to_decimal(&v) {
                            sum += d;
                            any = true;
                        }
                    }
                    Ok(if any {
                        Value::Decimal(sum)
                    } else {
                        Value::Integer(0)
                    })
                }
                "COUNT" => {
                    let mut n: i64 = 0;
                    for a in args {
                        let v = self.eval(a).await?;
                        if matches!(
                            v,
                            Value::Integer(_)
                                | Value::Decimal(_)
                                | Value::Date(_)
                                | Value::Boolean(_)
                        ) {
                            n += 1;
                        }
                    }
                    Ok(Value::Integer(n))
                }
                "COUNTA" => {
                    let mut n: i64 = 0;
                    for a in args {
                        let v = self.eval(a).await?;
                        if !matches!(v, Value::Null) {
                            n += 1;
                        }
                    }
                    Ok(Value::Integer(n))
                }
                "COUNTBLANK" => {
                    let mut n: i64 = 0;
                    for a in args {
                        let v = self.eval(a).await?;
                        if matches!(v, Value::Null) {
                            n += 1;
                        }
                    }
                    Ok(Value::Integer(n))
                }
                "AVERAGE" => {
                    let mut sum = Decimal::ZERO;
                    let mut n = 0u32;
                    for a in args {
                        let v = self.eval(a).await?;
                        if let Some(d) = to_decimal(&v) {
                            sum += d;
                            n += 1;
                        }
                    }
                    if n == 0 {
                        Ok(Value::Null)
                    } else {
                        Ok(Value::Decimal(sum / Decimal::from(n)))
                    }
                }
                "MIN" | "MAX" => {
                    let mut best: Option<Decimal> = None;
                    for a in args {
                        let v = self.eval(a).await?;
                        if let Some(d) = to_decimal(&v) {
                            best = Some(match best {
                                None => d,
                                Some(b) => {
                                    if name == "MIN" {
                                        if d < b { d } else { b }
                                    } else if d > b {
                                        d
                                    } else {
                                        b
                                    }
                                }
                            });
                        }
                    }
                    Ok(best.map(Value::Decimal).unwrap_or(Value::Null))
                }
                "ROUND" | "ROUNDUP" | "ROUNDDOWN" => {
                    if args.len() < 2 {
                        return Err(FormulaError::Parse(format!("{}: needs 2 arguments", name)));
                    }
                    let x = self.eval(&args[0]).await?;
                    let n = self.eval(&args[1]).await?;
                    let xd = to_decimal(&x)
                        .ok_or_else(|| FormulaError::Parse("ROUND: bad value".into()))?;
                    let nd = to_decimal(&n)
                        .and_then(|d| d.to_i64())
                        .ok_or_else(|| FormulaError::Parse("ROUND: bad digits".into()))?;
                    Ok(Value::Decimal(round(xd, nd, name)))
                }
                "IF" => {
                    if args.is_empty() {
                        return Err(FormulaError::Parse("IF: missing condition".into()));
                    }
                    let cond = self.eval(&args[0]).await?;
                    let b = to_bool(&cond);
                    if b {
                        self.eval(&args[1]).await
                    } else if args.len() >= 3 {
                        self.eval(&args[2]).await
                    } else {
                        Ok(Value::Boolean(false))
                    }
                }
                "IFERROR" => match self.eval(&args[0]).await {
                    Ok(v) => Ok(v),
                    Err(_) => self.eval(&args[1]).await,
                },
                "IFNA" => match self.eval(&args[0]).await {
                    Ok(v) => Ok(v),
                    Err(FormulaError::Domain(_)) => self.eval(&args[1]).await,
                    Err(e) => Err(e),
                },
                other => Err(FormulaError::UnknownFunction(other.to_string())),
            }
        })
    }
}

fn to_decimal(v: &Value) -> Option<Decimal> {
    match v {
        Value::Integer(i) => Some(Decimal::from(*i)),
        Value::Decimal(d) => Some(*d),
        Value::Boolean(b) => Some(if *b { Decimal::ONE } else { Decimal::ZERO }),
        _ => None,
    }
}

fn to_bool(v: &Value) -> bool {
    match v {
        Value::Boolean(b) => *b,
        Value::Integer(i) => *i != 0,
        Value::Decimal(d) => !d.is_zero(),
        Value::Null => false,
        _ => false,
    }
}

fn neg(v: &Value) -> Result<Value, FormulaError> {
    match v {
        Value::Integer(i) => Ok(Value::Integer(-i)),
        Value::Decimal(d) => Ok(Value::Decimal(-*d)),
        _ => Err(FormulaError::Parse("cannot negate non-number".into())),
    }
}

fn binary(op: BinaryOp, a: &Value, b: &Value) -> Result<Value, FormulaError> {
    if matches!(op, BinaryOp::Eq) {
        return Ok(Value::Boolean(a == b));
    }
    let da = to_decimal(a).ok_or_else(|| FormulaError::Parse("non-number in binary".into()))?;
    let db = to_decimal(b).ok_or_else(|| FormulaError::Parse("non-number in binary".into()))?;
    match op {
        BinaryOp::Add => Ok(Value::Decimal(da + db)),
        BinaryOp::Sub => Ok(Value::Decimal(da - db)),
        BinaryOp::Mul => Ok(Value::Decimal(da * db)),
        BinaryOp::Div => {
            if db.is_zero() {
                Err(FormulaError::DivisionByZero)
            } else {
                Ok(Value::Decimal(da / db))
            }
        }
        BinaryOp::Eq => unreachable!(),
    }
}

fn round(x: Decimal, digits: i64, mode: &str) -> Decimal {
    let factor =
        Decimal::from_i64(10_i64.pow(digits.unsigned_abs() as u32)).unwrap_or(Decimal::ONE);
    let scaled = x * factor;
    let rounded = match mode {
        "ROUND" => scaled.round(),
        "ROUNDUP" => scaled.ceil(),
        "ROUNDDOWN" => scaled.floor(),
        _ => scaled,
    };
    rounded / factor
}
