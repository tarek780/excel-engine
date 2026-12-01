//! SUM.

use async_trait::async_trait;
use domain::{FunctionSignature, Value};
use rust_decimal::Decimal;

use crate::error::TransformError;
use crate::function::{FunctionContext, FunctionResult, TransformFunction};
use crate::functions::aggregate_signature;

/// SUM aggregate.
pub struct Sum;

#[async_trait]
impl TransformFunction for Sum {
    fn signature(&self) -> &FunctionSignature {
        use std::sync::OnceLock;
        static SIG: OnceLock<FunctionSignature> = OnceLock::new();
        SIG.get_or_init(|| aggregate_signature("builtin.sum", "Sum of numeric values"))
    }

    async fn execute(&self, ctx: &FunctionContext<'_>) -> Result<FunctionResult, TransformError> {
        let mut total = Decimal::ZERO;
        for v in ctx.inputs {
            if let Some(d) = to_decimal(v) {
                total += d;
            }
        }
        Ok(FunctionResult::Scalar(Value::Decimal(total)))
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
