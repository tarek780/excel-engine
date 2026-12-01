//! COUNT.

use async_trait::async_trait;
use domain::{FunctionSignature, Value};

use crate::error::TransformError;
use crate::function::{FunctionContext, FunctionResult, TransformFunction};
use crate::functions::aggregate_signature;

/// COUNT aggregate.
pub struct Count;

#[async_trait]
impl TransformFunction for Count {
    fn signature(&self) -> &FunctionSignature {
        use std::sync::OnceLock;
        static SIG: OnceLock<FunctionSignature> = OnceLock::new();
        SIG.get_or_init(|| aggregate_signature("builtin.count", "Count of non-null numeric values"))
    }

    async fn execute(&self, ctx: &FunctionContext<'_>) -> Result<FunctionResult, TransformError> {
        let n = ctx
            .inputs
            .iter()
            .filter(|v| matches!(v, Value::Integer(_) | Value::Decimal(_) | Value::Boolean(_)))
            .count();
        Ok(FunctionResult::Scalar(Value::Integer(n as i64)))
    }
}
