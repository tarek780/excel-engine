//! AVERAGE.

use async_trait::async_trait;
use domain::{FunctionSignature, Value};
use rust_decimal::Decimal;

use crate::error::TransformError;
use crate::function::{FunctionContext, FunctionResult, TransformFunction};
use crate::functions::aggregate_signature;

/// AVERAGE aggregate.
pub struct Average;

#[async_trait]
impl TransformFunction for Average {
    fn signature(&self) -> &FunctionSignature {
        use std::sync::OnceLock;
        static SIG: OnceLock<FunctionSignature> = OnceLock::new();
        SIG.get_or_init(|| aggregate_signature("builtin.average", "Arithmetic mean"))
    }

    async fn execute(&self, ctx: &FunctionContext<'_>) -> Result<FunctionResult, TransformError> {
        let mut sum = Decimal::ZERO;
        let mut n = 0u32;
        for v in ctx.inputs {
            if let Some(d) = to_decimal(v) {
                sum += d;
                n += 1;
            }
        }
        if n == 0 {
            Ok(FunctionResult::Scalar(Value::Null))
        } else {
            Ok(FunctionResult::Scalar(Value::Decimal(
                sum / Decimal::from(n),
            )))
        }
    }
}

fn to_decimal(v: &Value) -> Option<Decimal> {
    match v {
        Value::Integer(i) => Some(Decimal::from(*i)),
        Value::Decimal(d) => Some(*d),
        _ => None,
    }
}
