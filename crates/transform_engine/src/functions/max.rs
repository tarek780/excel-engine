//! MAX.

use async_trait::async_trait;
use domain::{FunctionSignature, Value};
use rust_decimal::Decimal;

use crate::error::TransformError;
use crate::function::{FunctionContext, FunctionResult, TransformFunction};
use crate::functions::aggregate_signature;

/// MAX aggregate.
pub struct Max;

#[async_trait]
impl TransformFunction for Max {
    fn signature(&self) -> &FunctionSignature {
        use std::sync::OnceLock;
        static SIG: OnceLock<FunctionSignature> = OnceLock::new();
        SIG.get_or_init(|| aggregate_signature("builtin.max", "Maximum numeric value"))
    }

    async fn execute(&self, ctx: &FunctionContext<'_>) -> Result<FunctionResult, TransformError> {
        let mut best: Option<Decimal> = None;
        for v in ctx.inputs {
            if let Some(d) = to_decimal(v) {
                best = Some(best.map_or(d, |b| if d > b { d } else { b }));
            }
        }
        Ok(FunctionResult::Scalar(
            best.map(Value::Decimal).unwrap_or(Value::Null),
        ))
    }
}

fn to_decimal(v: &Value) -> Option<Decimal> {
    match v {
        Value::Integer(i) => Some(Decimal::from(*i)),
        Value::Decimal(d) => Some(*d),
        _ => None,
    }
}
